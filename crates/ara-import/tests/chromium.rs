use ara_import::chromium::*;
use rusqlite::{params, Connection};

fn key() -> [u8; 16] {
    derive_key("test-safe-storage-secret")
}

#[test]
fn v10_round_trip() {
    let k = key();
    let blob = encrypt_v10(&k, b"hunter2");
    assert!(blob.starts_with(b"v10"));
    assert_eq!(decrypt_v10(&k, &blob).unwrap(), b"hunter2");
}

#[test]
fn decrypt_rejects_wrong_key_and_garbage() {
    let blob = encrypt_v10(&key(), b"secret value here");
    assert!(decrypt_v10(&derive_key("other"), &blob).is_none_or(|v| v != b"secret value here"));
    assert!(decrypt_v10(&key(), b"v10short").is_none());
    assert!(decrypt_v10(&key(), b"plain").is_none());
}

#[test]
fn chrome_time_converts_to_unix_ms() {
    // 2024-01-01T00:00:00Z
    assert_eq!(chrome_time_to_unix_ms(13348540800000000), 1704067200000);
    assert_eq!(chrome_time_to_unix_ms(0), 0);
}

#[test]
fn reads_logins() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Login Data");
    let c = Connection::open(&path).unwrap();
    c.execute_batch("CREATE TABLE logins (origin_url TEXT, username_value TEXT, password_value BLOB, blacklisted_by_user INTEGER, date_last_used INTEGER);").unwrap();
    let k = key();
    c.execute(
        "INSERT INTO logins VALUES (?1, ?2, ?3, 0, 0)",
        params!["https://example.com/login", "sam", encrypt_v10(&k, b"pw1")],
    )
    .unwrap();
    c.execute(
        "INSERT INTO logins VALUES (?1, ?2, ?3, 1, 0)",
        params!["https://never.com/", "", Vec::<u8>::new()],
    )
    .unwrap();
    drop(c);
    let logins = read_logins(&path, &k).unwrap();
    assert_eq!(logins.len(), 1);
    assert_eq!(logins[0].origin, "https://example.com");
    assert_eq!(logins[0].username, "sam");
    assert_eq!(logins[0].password, "pw1");
}

#[test]
fn reads_cookies_and_strips_v24_host_digest() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Cookies");
    let c = Connection::open(&path).unwrap();
    c.execute_batch(
        "CREATE TABLE meta (key TEXT, value TEXT); INSERT INTO meta VALUES ('version', '24');
         CREATE TABLE cookies (host_key TEXT, name TEXT, value TEXT, encrypted_value BLOB, path TEXT, expires_utc INTEGER, is_secure INTEGER, is_httponly INTEGER, samesite INTEGER, has_expires INTEGER);",
    )
    .unwrap();
    let k = key();
    let mut plain = vec![0u8; 32];
    plain.extend_from_slice(b"session-token");
    c.execute(
        "INSERT INTO cookies VALUES ('.example.com', 'sid', '', ?1, '/', 13348540800000000, 1, 1, 1, 1)",
        params![encrypt_v10(&k, &plain)],
    )
    .unwrap();
    drop(c);
    let cookies = read_cookies(&path, &k).unwrap();
    assert_eq!(cookies.len(), 1);
    let ck = &cookies[0];
    assert_eq!(
        (ck.domain.as_str(), ck.name.as_str(), ck.value.as_str()),
        (".example.com", "sid", "session-token")
    );
    assert!(ck.secure && ck.http_only);
    assert_eq!(ck.expires_unix_ms, Some(1704067200000));
    assert_eq!(ck.same_site, SameSite::Lax);
}

#[test]
fn reads_history_most_visited_first() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("History");
    let c = Connection::open(&path).unwrap();
    c.execute_batch(
        "CREATE TABLE urls (url TEXT, title TEXT, visit_count INTEGER, last_visit_time INTEGER, hidden INTEGER);
         INSERT INTO urls VALUES ('https://a.com/', 'A', 3, 13348540800000000, 0);
         INSERT INTO urls VALUES ('https://b.com/', 'B', 9, 13348540800000000, 0);
         INSERT INTO urls VALUES ('https://h.com/', 'H', 50, 13348540800000000, 1);",
    )
    .unwrap();
    drop(c);
    let h = read_history(&path, 100).unwrap();
    assert_eq!(
        h.iter().map(|v| v.url.as_str()).collect::<Vec<_>>(),
        vec!["https://b.com/", "https://a.com/"]
    );
}

#[test]
fn reads_bookmarks_tree() {
    let json = r#"{"roots":{"bookmark_bar":{"type":"folder","name":"Bookmarks bar","children":[
        {"type":"url","name":"Docs","url":"https://docs.rs/"},
        {"type":"folder","name":"Work","children":[{"type":"url","name":"CI","url":"https://ci.example/"}]}
    ]},"other":{"type":"folder","name":"Other","children":[]}}}"#;
    let roots = parse_bookmarks(json).unwrap();
    assert_eq!(roots.len(), 1, "empty roots are dropped");
    match &roots[0] {
        Bookmark::Folder { name, children } => {
            assert_eq!(name, "Bookmarks bar");
            assert_eq!(children.len(), 2);
        }
        _ => panic!(),
    }
}

#[test]
fn reads_favicons_for_pages_largest_first() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("Favicons");
    let c = Connection::open(&path).unwrap();
    c.execute_batch(
        "CREATE TABLE icon_mapping (page_url TEXT, icon_id INTEGER);
         CREATE TABLE favicon_bitmaps (icon_id INTEGER, image_data BLOB, width INTEGER);
         INSERT INTO icon_mapping VALUES ('https://a.com/page', 1);
         INSERT INTO favicon_bitmaps VALUES (1, x'89504E47AA', 16);
         INSERT INTO favicon_bitmaps VALUES (1, x'89504E47BB', 32);",
    )
    .unwrap();
    drop(c);
    let icons = read_favicons(
        &path,
        &[
            "https://a.com/page".to_string(),
            "https://none.com/".to_string(),
        ],
    )
    .unwrap();
    assert_eq!(icons.len(), 1);
    assert!(icons["https://a.com/page"].starts_with("data:image/png;base64,"));
    assert!(
        icons["https://a.com/page"].ends_with("iVBOR7s="),
        "{}",
        icons["https://a.com/page"]
    );
}
