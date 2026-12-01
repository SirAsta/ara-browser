use ara_shield::Shield;

const LIST: &str = "\
||ads.example.com^
||tracker.net^$third-party
@@||ads.example.com/allowed.js
example.org##.banner-ad
##.global-ad
this is not [a valid ### filter ((
";

fn shield() -> Shield {
    Shield::from_lists(&[LIST])
}

#[test]
fn blocks_listed_host() {
    assert!(shield().should_block(
        "https://ads.example.com/x.js",
        "https://site.com/",
        "script"
    ));
}

#[test]
fn exception_wins() {
    assert!(!shield().should_block(
        "https://ads.example.com/allowed.js",
        "https://site.com/",
        "script"
    ));
}

#[test]
fn third_party_option_respected() {
    let s = shield();
    assert!(s.should_block("https://tracker.net/p.gif", "https://news.com/", "image"));
    assert!(!s.should_block("https://tracker.net/p.gif", "https://tracker.net/", "image"));
}

#[test]
fn unrelated_request_allowed() {
    assert!(!shield().should_block("https://cdn.site.com/app.js", "https://site.com/", "script"));
}

#[test]
fn relaxed_site_blocks_nothing() {
    let mut s = shield();
    s.relax("site.com");
    assert!(s.is_relaxed("site.com"));
    assert!(s.is_relaxed("www.site.com"));
    assert!(!s.should_block(
        "https://ads.example.com/x.js",
        "https://www.site.com/",
        "script"
    ));
    s.unrelax("site.com");
    assert!(s.should_block(
        "https://ads.example.com/x.js",
        "https://www.site.com/",
        "script"
    ));
}

#[test]
fn garbage_input_does_not_panic() {
    let s = Shield::from_lists(&["\u{0}\u{1}##\n||\n@@\n$$$$", ""]);
    assert!(!s.should_block("not a url", "", "script"));
}

#[test]
fn cosmetic_css_has_site_and_generic_rules() {
    let css = shield().cosmetic_css("https://example.org/page");
    assert!(css.contains(".banner-ad"));
    assert!(!shield()
        .cosmetic_css("https://other.org/")
        .contains(".banner-ad"));
}

#[test]
fn zapped_selector_is_hidden_on_that_host() {
    let mut s = shield();
    s.zap("news.com", "#cookie-wall");
    assert!(s
        .cosmetic_css("https://news.com/a")
        .contains("#cookie-wall{display:none!important}"));
    assert!(!s
        .cosmetic_css("https://elsewhere.com/")
        .contains("#cookie-wall"));
    assert_eq!(s.zaps_for("news.com"), vec!["#cookie-wall".to_string()]);
}

#[test]
fn content_rules_json_is_valid_array_with_block_rule() {
    let mut s = shield();
    s.relax("site.com");
    let json = s.content_rules_json();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    let rules = v.as_array().unwrap();
    assert!(rules.iter().any(|r| r["action"]["type"] == "block"));
    let last = rules.last().unwrap();
    assert_eq!(last["action"]["type"], "ignore-previous-rules");
    assert!(last["trigger"]["if-domain"]
        .to_string()
        .contains("site.com"));
}

#[test]
fn bundled_lists_block_real_ad_and_tracker_hosts() {
    let s = Shield::bundled();
    assert!(s.should_block(
        "https://securepubads.g.doubleclick.net/tag/js/gpt.js",
        "https://news.com/",
        "script"
    ));
    assert!(s.should_block(
        "https://www.google-analytics.com/analytics.js",
        "https://news.com/",
        "script"
    ));
    assert!(!s.should_block("https://news.com/app.js", "https://news.com/", "script"));
}

#[test]
fn bundled_content_rules_fit_webkit_limit() {
    let json = Shield::bundled().network_rules_json();
    let rules: Vec<serde_json::Value> = serde_json::from_str(&json).unwrap();
    eprintln!("content rules: {} ({} KB)", rules.len(), json.len() / 1024);
    assert!(rules.len() > 1000);
    assert!(
        rules.len() < 150_000,
        "WebKit rejects lists over 150k rules"
    );
}

#[test]
fn network_rules_drop_cosmetic_actions_and_keep_relax() {
    let mut s = shield();
    s.relax("site.com");
    let rules: Vec<serde_json::Value> = serde_json::from_str(&s.network_rules_json()).unwrap();
    assert!(rules
        .iter()
        .all(|r| r["action"]["type"] != "css-display-none"));
    assert!(rules.iter().any(|r| r["action"]["type"] == "block"));
    assert_eq!(
        rules.last().unwrap()["action"]["type"],
        "ignore-previous-rules"
    );
}

#[test]
fn adopting_settings_keeps_relax_and_zaps_across_list_reloads() {
    let mut empty = Shield::from_lists(&[]);
    empty.relax("site.com");
    empty.zap("news.com", "#wall");
    let mut full = shield();
    full.adopt_settings(&empty);
    assert!(full.is_relaxed("site.com"));
    assert_eq!(full.zaps_for("news.com"), vec!["#wall".to_string()]);
    assert!(full.should_block(
        "https://ads.example.com/x.js",
        "https://other.com/",
        "script"
    ));
}
