use ara_import::browsers::*;

#[test]
fn known_browsers_have_profile_and_keychain_names() {
    let dia = browser("dia").unwrap();
    assert_eq!(dia.name, "Dia");
    assert_eq!(dia.safe_storage, ("Dia Safe Storage", "Dia"));
    assert!(dia.profile_dir.ends_with("Dia/User Data/Default"));
    assert!(browser("chrome").is_some() && browser("arc").is_some() && browser("brave").is_some());
    assert!(browser("netscape").is_none());
}

#[test]
fn parses_applescript_tab_lines() {
    let out = "https://mail.google.com/\tInbox\ttrue\nhttps://x.com/home\tHome / X\tfalse\n\nnot-a-url\tbad\tfalse\n";
    let tabs = parse_tab_lines(out);
    assert_eq!(tabs.len(), 2);
    assert_eq!(
        tabs[0],
        OpenTab {
            url: "https://mail.google.com/".into(),
            title: "Inbox".into(),
            pinned: true
        }
    );
    assert!(!tabs[1].pinned);
}
