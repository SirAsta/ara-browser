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

#[test]
fn tabs_script_uses_real_tab_characters() {
    // Inside `tell application "Dia"`, the word `tab` names Dia's tab class.
    let s = tabs_script("Dia", true);
    assert!(!s.contains("& tab &"));
    assert!(s.contains("character id 9"));
}

#[test]
fn repairs_urls_glued_to_titles_by_the_old_import() {
    let cases = [
        ("https://www.adafruit.com/order_historytabOrder%20History%20:%20Adafruit%20Industriestabfalse", Some("https://www.adafruit.com/order_history")),
        ("https://aside.com/tabAside%2520%7C%2520The%2520browsertabtrue", Some("https://aside.com/")),
        ("https://github.com/acme/app/pull/5tabAdd commerce flowtabfalse", Some("https://github.com/acme/app/pull/5")),
        ("https://app.soxton.ai/companytabSoxtontabfalse", Some("https://app.soxton.ai/company")),
        ("https://example.com/settings/tabs/general", None),
        ("https://example.com/", None),
    ];
    for (input, want) in cases {
        assert_eq!(repair_glued_url(input).as_deref(), want, "{input}");
    }
}
