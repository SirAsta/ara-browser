use ara_url::{default_site_searches, search_url};

#[test]
fn search_url_encodes_query() {
    let u = search_url("https://duckduckgo.com/?q={q}", "rust & tauri");
    assert_eq!(u.as_str(), "https://duckduckgo.com/?q=rust+%26+tauri");
}

#[test]
fn default_site_searches_have_unique_keywords_and_placeholder() {
    let all = default_site_searches();
    assert!(all.iter().any(|s| s.keyword == "g"));
    let mut keys: Vec<_> = all.iter().map(|s| s.keyword.clone()).collect();
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), all.len());
    assert!(all.iter().all(|s| s.template.contains("{q}")));
}
