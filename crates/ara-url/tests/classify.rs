use ara_url::{classify_input, Input};

fn url_of(raw: &str) -> String {
    match classify_input(raw) {
        Some(Input::Url(u)) => u.to_string(),
        other => panic!("expected Url for {raw:?}, got {other:?}"),
    }
}

fn is_search(raw: &str) -> bool {
    matches!(classify_input(raw), Some(Input::Search(_)))
}

#[test]
fn classify_bare_domain_gets_https() {
    assert_eq!(url_of("github.com"), "https://github.com/");
}

#[test]
fn classify_localhost_with_port_uses_http() {
    assert_eq!(url_of("localhost:3000"), "http://localhost:3000/");
}

#[test]
fn classify_ipv4_uses_http() {
    assert_eq!(url_of("192.168.1.1"), "http://192.168.1.1/");
}

#[test]
fn classify_about_blank_is_url() {
    assert_eq!(url_of("about:blank"), "about:blank");
}

#[test]
fn classify_file_url_is_url() {
    assert_eq!(url_of("file:///tmp/x.html"), "file:///tmp/x.html");
}

#[test]
fn classify_full_url_kept() {
    assert_eq!(
        url_of("https://example.com/a?b=1"),
        "https://example.com/a?b=1"
    );
}

#[test]
fn classify_words_are_search() {
    assert!(is_search("rust lang"));
}

#[test]
fn classify_dotted_word_is_url() {
    assert_eq!(url_of("node.js"), "https://node.js/");
}

#[test]
fn classify_question_with_number_is_search() {
    assert!(is_search("what is 2.5"));
}

#[test]
fn classify_single_word_is_search() {
    assert!(is_search("weather"));
}

#[test]
fn classify_blank_is_none() {
    assert!(classify_input("   ").is_none());
    assert!(classify_input("").is_none());
}

#[test]
fn classify_trims_whitespace() {
    assert_eq!(url_of("  example.com  "), "https://example.com/");
}

#[test]
fn classify_numeric_decimal_is_search() {
    assert!(is_search("3.14"));
}
