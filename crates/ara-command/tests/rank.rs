use ara_command::{rank, CommandEntry, Context, Item, TabEntry};

fn ctx() -> Context {
    Context {
        tabs: vec![
            TabEntry {
                id: 1,
                title: "Rust Book".into(),
                url: "https://doc.rust-lang.org/book/".into(),
                space: "Personal".into(),
            },
            TabEntry {
                id: 2,
                title: "Inbox".into(),
                url: "https://mail.google.com/".into(),
                space: "Work".into(),
            },
        ],
        archive: vec![],
        history: vec![],
        site_searches: ara_url::default_site_searches(),
        search_template: "https://duckduckgo.com/?q={q}".into(),
        commands: vec![CommandEntry {
            id: "split".into(),
            title: "Split view".into(),
            shortcut: Some("⌘\\".into()),
        }],
    }
}

#[test]
fn url_input_navigates_first() {
    let items = rank("github.com", &ctx());
    assert_eq!(
        items[0],
        Item::Navigate {
            url: "https://github.com/".into()
        }
    );
}

#[test]
fn query_matching_tab_lists_switch() {
    let items = rank("rust bo", &ctx());
    assert!(matches!(items[0], Item::Search { .. }));
    assert!(items
        .iter()
        .any(|i| matches!(i, Item::SwitchTab { id: 1, .. })));
    assert!(!items
        .iter()
        .any(|i| matches!(i, Item::SwitchTab { id: 2, .. })));
}

#[test]
fn keyword_tab_gives_site_search_only() {
    let items = rank("g\trust", &ctx());
    assert_eq!(items.len(), 1);
    match &items[0] {
        Item::SiteSearch { keyword, url, .. } => {
            assert_eq!(keyword, "g");
            assert_eq!(url, "https://www.google.com/search?q=rust");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn keyword_space_suggests_site_search_after_search() {
    let items = rank("yt lofi", &ctx());
    assert!(matches!(items[0], Item::Search { .. }));
    assert!(matches!(&items[1], Item::SiteSearch { keyword, .. } if keyword == "yt"));
}

#[test]
fn empty_query_lists_open_tabs() {
    let items = rank("", &ctx());
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|i| matches!(i, Item::SwitchTab { .. })));
}

#[test]
fn commands_are_findable() {
    let items = rank("split", &ctx());
    assert!(items
        .iter()
        .any(|i| matches!(i, Item::Command { id, .. } if id == "split")));
}

#[test]
fn search_item_uses_template() {
    let items = rank("hello world", &ctx());
    assert_eq!(
        items[0],
        Item::Search {
            q: "hello world".into(),
            url: "https://duckduckgo.com/?q=hello+world".into()
        }
    );
}

#[test]
fn history_is_suggested_after_tabs() {
    let mut c = ctx();
    c.history = vec![ara_command::HistoryEntry {
        url: "https://www.rust-lang.org/learn".into(),
        title: "Learn Rust".into(),
    }];
    let items = rank("learn rust", &c);
    assert!(items.iter().any(
        |i| matches!(i, Item::History { url, .. } if url == "https://www.rust-lang.org/learn")
    ));
}
