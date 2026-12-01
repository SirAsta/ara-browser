use ara_url::clean_url;
use url::Url;

fn clean(s: &str) -> String {
    clean_url(&Url::parse(s).unwrap()).to_string()
}

#[test]
fn clean_strips_tracking_keeps_others_and_fragment() {
    assert_eq!(
        clean("https://a.com/p?utm_source=x&id=7&fbclid=y#top"),
        "https://a.com/p?id=7#top"
    );
}

#[test]
fn clean_only_tracking_leaves_no_query() {
    assert_eq!(
        clean("https://a.com/p?utm_medium=x&gclid=1"),
        "https://a.com/p"
    );
}

#[test]
fn clean_strips_known_ids() {
    for k in [
        "gclid", "mc_eid", "igshid", "ref_src", "_hsenc", "yclid", "msclkid", "dclid",
    ] {
        assert_eq!(
            clean(&format!("https://a.com/?{k}=1&q=2")),
            "https://a.com/?q=2",
            "{k}"
        );
    }
}

#[test]
fn clean_keeps_param_order_and_repeats() {
    assert_eq!(
        clean("https://a.com/?b=2&utm_x=1&a=1&b=3"),
        "https://a.com/?b=2&a=1&b=3"
    );
}

#[test]
fn clean_si_only_on_youtube() {
    assert_eq!(clean("https://youtu.be/abc?si=xyz"), "https://youtu.be/abc");
    assert_eq!(
        clean("https://www.youtube.com/watch?v=1&si=xyz"),
        "https://www.youtube.com/watch?v=1"
    );
    assert_eq!(
        clean("https://other.com/?si=keep"),
        "https://other.com/?si=keep"
    );
}

#[test]
fn clean_unwraps_google_redirect() {
    assert_eq!(
        clean("https://www.google.com/url?q=https%3A%2F%2Fexample.com%2Fx%3Futm_source%3Dg&sa=D"),
        "https://example.com/x"
    );
}

#[test]
fn clean_unwraps_facebook_redirect() {
    assert_eq!(
        clean("https://l.facebook.com/l.php?u=https%3A%2F%2Fexample.com%2F&h=AT0"),
        "https://example.com/"
    );
}

#[test]
fn clean_leaves_plain_url_alone() {
    assert_eq!(clean("https://example.com/a/b"), "https://example.com/a/b");
}
