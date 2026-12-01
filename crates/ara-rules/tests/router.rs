use ara_rules::{Matcher, OpenAs, Router, Rule, RuleError};
use url::Url;

fn rule(m: Matcher, space: u64) -> Rule {
    Rule {
        matcher: m,
        space,
        profile: None,
        open_as: OpenAs::Tab,
        background: false,
    }
}

fn u(s: &str) -> Url {
    Url::parse(s).unwrap()
}

#[test]
fn host_glob_matches_subdomains_and_apex() {
    let r = Router::new(vec![rule(Matcher::Host("*.youtube.com".into()), 2)]).unwrap();
    assert_eq!(r.route(&u("https://m.youtube.com/watch")).unwrap().space, 2);
    assert_eq!(r.route(&u("https://youtube.com/")).unwrap().space, 2);
    assert!(r.route(&u("https://notyoutube.com/")).is_none());
}

#[test]
fn exact_host_is_case_insensitive() {
    let r = Router::new(vec![rule(Matcher::Host("x.com".into()), 3)]).unwrap();
    assert!(r.route(&u("https://X.com/home")).is_some());
    assert!(r.route(&u("https://a.x.com/")).is_none());
}

#[test]
fn prefix_match() {
    let r = Router::new(vec![rule(
        Matcher::Prefix("https://github.com/acme/".into()),
        4,
    )])
    .unwrap();
    assert!(r.route(&u("https://github.com/acme/app/pull/1")).is_some());
    assert!(r.route(&u("https://github.com/other/")).is_none());
}

#[test]
fn regex_match_and_bad_regex() {
    let r = Router::new(vec![rule(
        Matcher::Regex(r"figma\.com/(file|design)/".into()),
        5,
    )])
    .unwrap();
    assert!(r.route(&u("https://www.figma.com/design/abc")).is_some());
    let bad = Router::new(vec![rule(Matcher::Regex("(".into()), 5)]);
    assert!(matches!(bad, Err(RuleError::BadRegex { index: 0, .. })));
}

#[test]
fn first_match_wins() {
    let r = Router::new(vec![
        rule(Matcher::Host("github.com".into()), 1),
        rule(Matcher::Prefix("https://github.com/".into()), 2),
    ])
    .unwrap();
    assert_eq!(r.route(&u("https://github.com/x")).unwrap().space, 1);
}

#[test]
fn empty_router_routes_nothing() {
    assert!(Router::default().route(&u("https://a.com/")).is_none());
}
