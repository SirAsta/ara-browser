use ara_kernel::{Workspace, Zone};
use ara_store::Store;

#[test]
fn workspace_round_trips() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ara.db");
    let mut w = Workspace::new_default();
    let t = w.open_tab("https://a.com/", Zone::Pinned(None), true);
    {
        let s = Store::open(&path).unwrap();
        s.save_workspace(&w).unwrap();
    }
    let s = Store::open(&path).unwrap();
    let back = s.load_workspace().unwrap();
    assert_eq!(back.tab(t).unwrap().url, "https://a.com/");
    assert_eq!(back.active_tab(), Some(t));
}

#[test]
fn missing_state_loads_none() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("x.db")).unwrap();
    assert!(s.load_workspace().is_none());
}

#[test]
fn creates_missing_directories() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a/b/c/ara.db");
    Store::open(&path).unwrap();
    assert!(path.exists());
}

#[test]
fn corrupt_file_is_moved_aside_and_fresh_db_used() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("ara.db");
    std::fs::write(
        &path,
        b"this is definitely not sqlite, just garbage bytes ......",
    )
    .unwrap();
    let s = Store::open(&path).unwrap();
    assert!(s.load_workspace().is_none());
    s.save_workspace(&Workspace::new_default()).unwrap();
    let moved = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .any(|e| e.file_name().to_string_lossy().contains(".corrupt-"));
    assert!(moved);
}

#[test]
fn unparseable_state_loads_none() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("x.db")).unwrap();
    s.put_raw("workspace", "{not json").unwrap();
    assert!(s.load_workspace().is_none());
}

#[test]
fn generic_values_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("x.db")).unwrap();
    s.put("relaxed", &vec!["a.com".to_string()]).unwrap();
    let v: Vec<String> = s.get("relaxed").unwrap();
    assert_eq!(v, vec!["a.com"]);
    assert!(s.get::<Vec<String>>("nope").is_none());
}

#[test]
fn unparseable_workspace_is_kept_aside_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("x.db")).unwrap();
    s.put_raw("workspace", "{not json").unwrap();
    assert!(s.load_workspace().is_none());
    let kept = s.keys_with_prefix("workspace.corrupt-");
    assert_eq!(kept.len(), 1);
    assert_eq!(s.get_raw(&kept[0]).as_deref(), Some("{not json"));
}

#[test]
fn history_records_merges_and_ranks() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("x.db")).unwrap();
    s.record_visit("https://a.com/", "A").unwrap();
    s.record_visit("https://a.com/", "A page").unwrap();
    s.add_visits(&[ara_store::HistoryRow {
        url: "https://b.com/".into(),
        title: "B".into(),
        visits: 10,
        last_ms: 5,
    }])
    .unwrap();
    s.add_visits(&[ara_store::HistoryRow {
        url: "https://a.com/".into(),
        title: "".into(),
        visits: 1,
        last_ms: 1,
    }])
    .unwrap();
    let top = s.top_history(10);
    assert_eq!(top[0].url, "https://b.com/");
    let a = top.iter().find(|h| h.url == "https://a.com/").unwrap();
    assert_eq!(
        a.visits, 2,
        "re-importing keeps the larger count instead of adding"
    );
    assert_eq!(
        a.title, "A page",
        "an empty imported title doesn't erase a real one"
    );
}

#[test]
fn clear_history_empties_it() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&dir.path().join("x.db")).unwrap();
    s.record_visit("https://a.com/", "A").unwrap();
    s.clear_history().unwrap();
    assert!(s.top_history(10).is_empty());
}
