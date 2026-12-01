use ara_kernel::*;

const HOUR: u64 = 60 * 60 * 1000;

fn ws() -> Workspace {
    let mut w = Workspace::new_default();
    w.set_now(1_000);
    w
}

#[test]
fn default_has_one_space_and_profile() {
    let w = ws();
    assert_eq!(w.spaces.len(), 1);
    assert_eq!(w.profiles.len(), 1);
    assert_eq!(w.space(w.active_space).unwrap().profile, w.profiles[0].id);
}

#[test]
fn open_today_tab_lands_on_top_and_activates() {
    let mut w = ws();
    let a = w.open_tab("https://a.com/", Zone::Today, true);
    let b = w.open_tab("https://b.com/", Zone::Today, true);
    let s = w.space(w.active_space).unwrap();
    assert_eq!(s.today, vec![b, a]);
    assert_eq!(w.active_tab(), Some(b));
}

#[test]
fn closing_pinned_tab_keeps_pin_and_resets_url() {
    let mut w = ws();
    let t = w.open_tab("https://mail.com/inbox", Zone::Today, true);
    w.pin(t, None).unwrap();
    w.update_tab(
        t,
        TabUpdate {
            url: Some("https://mail.com/thread/9".into()),
            ..Default::default()
        },
    );
    w.close_tab(t);
    let s = w.space(w.active_space).unwrap();
    assert_eq!(s.pinned, vec![PinnedNode::Tab(t)]);
    let tab = w.tab(t).unwrap();
    assert_eq!(tab.url, "https://mail.com/inbox");
    assert_eq!(tab.state, TabState::Sleeping);
}

#[test]
fn closing_today_tab_archives_it() {
    let mut w = ws();
    let t = w.open_tab("https://a.com/", Zone::Today, true);
    w.close_tab(t);
    assert!(w.tab(t).is_none());
    assert_eq!(w.archive.len(), 1);
    assert_eq!(w.archive[0].tab.url, "https://a.com/");
}

#[test]
fn open_from_pinned_creates_today_tab_and_keeps_source() {
    let mut w = ws();
    let p = w.open_tab("https://docs.com/", Zone::Pinned(None), true);
    let opened = w.open_from(p, "https://docs.com/page2");
    assert_ne!(opened, p);
    assert_eq!(w.tab(p).unwrap().url, "https://docs.com/");
    assert_eq!(w.space(w.active_space).unwrap().today, vec![opened]);
    assert_eq!(w.active_tab(), Some(opened));
}

#[test]
fn open_from_today_navigates_in_place() {
    let mut w = ws();
    let t = w.open_tab("https://a.com/", Zone::Today, true);
    assert_eq!(w.open_from(t, "https://a.com/2"), t);
    assert_eq!(w.tab(t).unwrap().url, "https://a.com/2");
}

#[test]
fn reset_to_home_returns_home_url() {
    let mut w = ws();
    let t = w.open_tab("https://app.com/home", Zone::Favorites, true);
    w.update_tab(
        t,
        TabUpdate {
            url: Some("https://app.com/deep".into()),
            ..Default::default()
        },
    );
    assert_eq!(w.reset_to_home(t).as_deref(), Some("https://app.com/home"));
    assert_eq!(w.tab(t).unwrap().url, "https://app.com/home");
}

#[test]
fn rename_overrides_display_title() {
    let mut w = ws();
    let t = w.open_tab("https://a.com/", Zone::Pinned(None), true);
    w.update_tab(
        t,
        TabUpdate {
            title: Some("Page".into()),
            ..Default::default()
        },
    );
    w.rename_tab(t, Some("My App".into()));
    assert_eq!(w.tab(t).unwrap().display_title(), "My App");
    w.rename_tab(t, None);
    assert_eq!(w.tab(t).unwrap().display_title(), "Page");
}

#[test]
fn archive_sweep_only_takes_stale_today_tabs() {
    let mut w = ws();
    let old = w.open_tab("https://old.com/", Zone::Today, false);
    let pinned = w.open_tab("https://pin.com/", Zone::Pinned(None), false);
    w.set_now(1_000 + 13 * HOUR);
    let fresh = w.open_tab("https://fresh.com/", Zone::Today, true);
    let swept = w.archive_sweep();
    assert_eq!(swept, vec![old]);
    assert!(w.tab(pinned).is_some());
    assert!(w.tab(fresh).is_some());
}

#[test]
fn archive_sweep_spares_audible_tabs() {
    let mut w = ws();
    let t = w.open_tab("https://music.com/", Zone::Today, false);
    w.update_tab(
        t,
        TabUpdate {
            audible: Some(true),
            ..Default::default()
        },
    );
    w.set_now(1_000 + 13 * HOUR);
    assert!(w.archive_sweep().is_empty());
}

#[test]
fn sleep_candidates_exclude_active_audible_and_pinned() {
    let mut w = ws();
    let idle = w.open_tab("https://idle.com/", Zone::Today, false);
    let loud = w.open_tab("https://loud.com/", Zone::Today, false);
    w.update_tab(
        loud,
        TabUpdate {
            audible: Some(true),
            ..Default::default()
        },
    );
    let _pin = w.open_tab("https://pin.com/", Zone::Pinned(None), false);
    let _active = w.open_tab("https://active.com/", Zone::Today, true);
    w.set_now(1_000 + HOUR);
    assert_eq!(w.sleep_candidates(), vec![idle]);
}

#[test]
fn sleep_candidates_include_background_space_tabs() {
    let mut w = ws();
    let home = w.active_space;
    let t = w.open_tab("https://a.com/", Zone::Today, true);
    let work = w.add_space("Work", w.profiles[0].id);
    w.switch_space(work);
    w.set_now(1_000 + HOUR);
    assert_eq!(w.sleep_candidates(), vec![t]);
    assert_eq!(w.space(home).unwrap().today, vec![t]);
}

#[test]
fn delete_folder_keeps_children_in_place() {
    let mut w = ws();
    let sp = w.active_space;
    let before = w.open_tab("https://0.com/", Zone::Pinned(None), false);
    let f = w.create_folder(sp, None, "Docs");
    let a = w.open_tab("https://a.com/", Zone::Pinned(Some(f)), false);
    let b = w.open_tab("https://b.com/", Zone::Pinned(Some(f)), true);
    w.delete_folder(f);
    let s = w.space(sp).unwrap();
    assert_eq!(
        s.pinned,
        vec![
            PinnedNode::Tab(before),
            PinnedNode::Tab(a),
            PinnedNode::Tab(b)
        ]
    );
    assert_eq!(w.active_tab(), Some(b));
}

#[test]
fn nested_folders() {
    let mut w = ws();
    let sp = w.active_space;
    let outer = w.create_folder(sp, None, "Work");
    let inner = w.create_folder(sp, Some(outer), "Specs");
    let t = w.open_tab("https://spec.com/", Zone::Pinned(Some(inner)), false);
    assert_eq!(w.zone_of(t), Some(Zone::Pinned(Some(inner))));
}

#[test]
fn closing_active_tab_activates_nearest_sibling() {
    let mut w = ws();
    let a = w.open_tab("https://a.com/", Zone::Today, false);
    let b = w.open_tab("https://b.com/", Zone::Today, false);
    let c = w.open_tab("https://c.com/", Zone::Today, false);
    // today order: c, b, a
    w.activate(b);
    w.close_tab(b);
    assert_eq!(w.active_tab(), Some(a));
    w.close_tab(a);
    assert_eq!(w.active_tab(), Some(c));
    w.close_tab(c);
    assert_eq!(w.active_tab(), None);
}

#[test]
fn split_caps_at_four_panes() {
    let mut w = ws();
    let t: Vec<_> = (0..5)
        .map(|i| w.open_tab(&format!("https://{i}.com/"), Zone::Today, false))
        .collect();
    let s = w.split(t[0], t[1]).unwrap();
    assert_eq!(w.split(t[0], t[2]).unwrap(), s);
    assert_eq!(w.split(t[0], t[3]).unwrap(), s);
    assert_eq!(w.split(t[0], t[4]), Err(KernelError::SplitFull));
    assert_eq!(w.split_of(t[0]).unwrap().panes.len(), 4);
}

#[test]
fn unsplit_last_pair_dissolves_split() {
    let mut w = ws();
    let a = w.open_tab("https://a.com/", Zone::Today, false);
    let b = w.open_tab("https://b.com/", Zone::Today, false);
    w.split(a, b).unwrap();
    w.unsplit_pane(b);
    assert!(w.split_of(a).is_none());
    assert!(w.tab(b).is_some());
}

#[test]
fn switch_space_restores_last_active_tab() {
    let mut w = ws();
    let home = w.active_space;
    let h = w.open_tab("https://home.com/", Zone::Today, true);
    let work = w.add_space("Work", w.profiles[0].id);
    w.switch_space(work);
    let wt = w.open_tab("https://work.com/", Zone::Today, true);
    w.switch_space(home);
    assert_eq!(w.active_tab(), Some(h));
    w.switch_space(work);
    assert_eq!(w.active_tab(), Some(wt));
}

#[test]
fn spaces_can_share_or_own_profiles() {
    let mut w = ws();
    let p0 = w.profiles[0].id;
    let shared = w.add_space("Reading", p0);
    let p1 = w.add_profile("Work");
    let own = w.add_space("Work", p1);
    assert_eq!(w.space(shared).unwrap().profile, p0);
    assert_eq!(w.space(own).unwrap().profile, p1);
    assert_ne!(
        w.profile(p0).unwrap().data_key,
        w.profile(p1).unwrap().data_key
    );
}

#[test]
fn clear_today_keeps_favorites_and_pinned() {
    let mut w = ws();
    let sp = w.active_space;
    let f = w.open_tab("https://fav.com/", Zone::Favorites, false);
    let p = w.open_tab("https://pin.com/", Zone::Pinned(None), false);
    w.open_tab("https://t1.com/", Zone::Today, true);
    w.open_tab("https://t2.com/", Zone::Today, false);
    w.clear_today(sp);
    let s = w.space(sp).unwrap();
    assert!(s.today.is_empty());
    assert_eq!(s.favorites, vec![f]);
    assert_eq!(s.pinned, vec![PinnedNode::Tab(p)]);
    assert_eq!(w.archive.len(), 2);
}

#[test]
fn restore_archived_reopens_in_today() {
    let mut w = ws();
    let t = w.open_tab("https://a.com/", Zone::Today, true);
    w.close_tab(t);
    let r = w.restore_archived(0).unwrap();
    assert_eq!(w.tab(r).unwrap().url, "https://a.com/");
    assert!(w.archive.is_empty());
    assert_eq!(w.active_tab(), Some(r));
}

#[test]
fn move_tab_into_folder_and_back_to_today() {
    let mut w = ws();
    let sp = w.active_space;
    let f = w.create_folder(sp, None, "F");
    let t = w.open_tab("https://a.com/", Zone::Today, true);
    w.move_node(NodeRef::Tab(t), Zone::Pinned(Some(f)), 0)
        .unwrap();
    assert_eq!(w.zone_of(t), Some(Zone::Pinned(Some(f))));
    assert_eq!(
        w.tab(t).unwrap().home_url.as_deref(),
        Some("https://a.com/")
    );
    w.move_node(NodeRef::Tab(t), Zone::Today, 0).unwrap();
    assert_eq!(w.zone_of(t), Some(Zone::Today));
    assert_eq!(w.tab(t).unwrap().home_url, None);
}

#[test]
fn folder_cannot_move_into_itself() {
    let mut w = ws();
    let sp = w.active_space;
    let a = w.create_folder(sp, None, "A");
    let b = w.create_folder(sp, Some(a), "B");
    assert_eq!(
        w.move_node(NodeRef::Folder(a), Zone::Pinned(Some(b)), 0),
        Err(KernelError::InvalidMove)
    );
}

#[test]
fn snapshot_serializes() {
    let mut w = ws();
    w.open_tab("https://a.com/", Zone::Favorites, true);
    let snap = w.snapshot();
    let json = serde_json::to_string(&snap).unwrap();
    assert!(json.contains("https://a.com/"));
    assert_eq!(snap.spaces.len(), 1);
}

#[test]
fn workspace_roundtrips_through_json() {
    let mut w = ws();
    let sp = w.active_space;
    let f = w.create_folder(sp, None, "F");
    w.open_tab("https://a.com/", Zone::Pinned(Some(f)), true);
    let json = serde_json::to_string(&w).unwrap();
    let back: Workspace = serde_json::from_str(&json).unwrap();
    assert_eq!(back.space(sp).unwrap().pinned, w.space(sp).unwrap().pinned);
    let next = back.clone().open_tab("https://b.com/", Zone::Today, false);
    assert!(w.tab(next).is_none(), "ids keep increasing after reload");
}

#[test]
fn moving_tab_across_profiles_unloads_it() {
    let mut w = ws();
    let t = w.open_tab("https://a.com/", Zone::Today, true);
    let shared = w.add_space("Reading", w.profiles[0].id);
    w.move_tab_to_space(t, shared);
    assert_eq!(
        w.tab(t).unwrap().state,
        TabState::Live,
        "same profile keeps the page"
    );
    let p = w.add_profile("Work");
    let work = w.add_space("Work", p);
    w.move_tab_to_space(t, work);
    assert_eq!(
        w.tab(t).unwrap().state,
        TabState::Sleeping,
        "new profile needs a new webview"
    );
}

#[test]
fn workspace_json_missing_fields_still_loads() {
    let w = ws();
    let mut v: serde_json::Value = serde_json::to_value(&w).unwrap();
    v.as_object_mut().unwrap().remove("splits");
    v.as_object_mut().unwrap().remove("archive");
    let back: Workspace = serde_json::from_value(v).unwrap();
    assert_eq!(back.spaces.len(), 1);
}

#[test]
fn repair_restores_counter_and_drops_dangling_ids() {
    let mut w = ws();
    let a = w.open_tab("https://a.com/", Zone::Today, true);
    let mut v: serde_json::Value = serde_json::to_value(&w).unwrap();
    v.as_object_mut().unwrap().remove("next_id");
    v["spaces"][0]["today"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!(9999));
    v["spaces"][0]["active"] = serde_json::json!(8888);
    let mut back: Workspace = serde_json::from_value(v).unwrap();
    back.repair();
    let b = back.open_tab("https://b.com/", Zone::Today, false);
    assert_ne!(a, b, "ids never collide after load");
    let sp = back.space(back.active_space).unwrap();
    assert!(!sp.today.contains(&TabId(9999)));
    assert_eq!(sp.active, None);
}

#[test]
fn default_search_is_google() {
    assert_eq!(
        Settings::default().search_template,
        "https://www.google.com/search?q={q}"
    );
}

#[test]
fn repair_moves_old_default_search_to_google() {
    let mut w = ws();
    w.settings.search_template = "https://duckduckgo.com/?q={q}".into();
    w.repair();
    assert_eq!(
        w.settings.search_template,
        "https://www.google.com/search?q={q}"
    );
    w.settings.search_template = "https://kagi.com/search?q={q}".into();
    w.repair();
    assert_eq!(
        w.settings.search_template, "https://kagi.com/search?q={q}",
        "a deliberate choice stays"
    );
}

#[test]
fn new_tab_page_is_a_today_tab_and_reused_when_blank() {
    let mut w = ws();
    let a = w.open_new_tab();
    assert_eq!(w.tab(a).unwrap().url, NEW_TAB_URL);
    assert!(w.tab(a).unwrap().is_new_tab());
    assert_eq!(w.tab(a).unwrap().display_title(), "New Tab");
    assert_eq!(w.active_tab(), Some(a));
    let b = w.open_tab("https://a.com/", Zone::Today, true);
    assert_eq!(w.open_new_tab(), a, "an untouched New Tab is reused");
    assert_eq!(w.space(w.active_space).unwrap().today.len(), 2);
    let _ = b;
}

#[test]
fn closing_new_tab_page_does_not_archive_it() {
    let mut w = ws();
    let a = w.open_new_tab();
    w.close_tab(a);
    assert!(w.tab(a).is_none());
    assert!(w.archive.is_empty());
}

#[test]
fn new_tab_pages_never_sleep_or_archive() {
    let mut w = ws();
    let a = w.open_new_tab();
    w.open_tab("https://b.com/", Zone::Today, true);
    w.set_now(1_000 + 13 * HOUR);
    assert!(!w.sleep_candidates().contains(&a));
    w.archive_sweep();
    assert!(w.archive.iter().all(|x| x.tab.url != NEW_TAB_URL));
}

#[test]
fn new_spaces_are_not_orange_and_old_orange_migrates() {
    let mut w = ws();
    assert_ne!(
        w.space(w.active_space).unwrap().accent.to_uppercase(),
        "#E8B04B"
    );
    let id = w.active_space;
    w.update_space(id, None, None, Some("#E8B04B".into()));
    w.repair();
    assert_eq!(w.space(id).unwrap().accent, DEFAULT_ACCENT);
}

#[test]
fn reserved_ids_are_unique_and_open_as_today_tabs() {
    let mut w = ws();
    let r = w.reserve_tab_id();
    let other = w.open_tab("https://x.com/", Zone::Today, false);
    assert_ne!(r, other);
    let t = w.open_reserved(r, "https://a.com/");
    assert_eq!(t, r);
    assert_eq!(w.tab(r).unwrap().url, "https://a.com/");
    assert_eq!(w.active_tab(), Some(r));
    assert_eq!(w.space(w.active_space).unwrap().today[0], r);
}

#[test]
fn open_reserved_takes_the_place_of_the_active_new_tab_page() {
    let mut w = ws();
    w.open_tab("https://b.com/", Zone::Today, false);
    let ntp = w.open_new_tab();
    let r = w.reserve_tab_id();
    w.open_reserved(r, "https://a.com/");
    assert!(w.tab(ntp).is_none());
    let today = &w.space(w.active_space).unwrap().today;
    assert_eq!(today.len(), 2);
    assert_eq!(today[0], r);
}

#[test]
fn settings_page_is_internal_reused_and_never_archived() {
    let mut w = ws();
    let s1 = w.open_settings();
    assert_eq!(w.tab(s1).unwrap().url, SETTINGS_URL);
    assert!(w.tab(s1).unwrap().is_internal());
    assert_eq!(w.tab(s1).unwrap().display_title(), "Settings");
    w.open_tab("https://a.com/", Zone::Today, true);
    assert_eq!(w.open_settings(), s1);
    assert_eq!(w.active_tab(), Some(s1));
    w.close_tab(s1);
    assert!(w.archive.is_empty());
}

#[test]
fn ai_is_off_and_preloading_on_by_default() {
    let s = Settings::default();
    assert!(!s.ai_enabled);
    assert!(s.preload);
}
