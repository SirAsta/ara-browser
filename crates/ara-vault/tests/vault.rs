use ara_vault::Vault;

fn vault(dir: &tempfile::TempDir) -> Vault {
    Vault::open(&dir.path().join("vault.db"), [7u8; 32]).unwrap()
}

#[test]
fn saves_and_finds_by_origin() {
    let d = tempfile::tempdir().unwrap();
    let v = vault(&d);
    v.save("https://example.com", "sam", "pw1").unwrap();
    v.save("https://other.com", "x", "pw2").unwrap();
    let found = v.find("https://example.com");
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].username.as_str(), found[0].password.as_str()),
        ("sam", "pw1")
    );
}

#[test]
fn saving_same_login_updates_password() {
    let d = tempfile::tempdir().unwrap();
    let v = vault(&d);
    v.save("https://example.com", "sam", "old").unwrap();
    v.save("https://example.com", "sam", "new").unwrap();
    let found = v.find("https://example.com");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].password, "new");
}

#[test]
fn passwords_are_encrypted_at_rest() {
    let d = tempfile::tempdir().unwrap();
    let v = vault(&d);
    v.save("https://example.com", "sam", "super-secret-password")
        .unwrap();
    drop(v);
    let raw = std::fs::read(d.path().join("vault.db")).unwrap();
    let needle = b"super-secret-password";
    assert!(!raw.windows(needle.len()).any(|w| w == needle));
}

#[test]
fn wrong_key_reads_nothing_instead_of_garbage() {
    let d = tempfile::tempdir().unwrap();
    vault(&d).save("https://example.com", "sam", "pw").unwrap();
    let other = Vault::open(&d.path().join("vault.db"), [9u8; 32]).unwrap();
    assert!(other.find("https://example.com").is_empty());
}

#[test]
fn list_and_delete() {
    let d = tempfile::tempdir().unwrap();
    let v = vault(&d);
    v.save("https://a.com", "u1", "p").unwrap();
    v.save("https://b.com", "u2", "p").unwrap();
    assert_eq!(v.list().len(), 2);
    v.delete("https://a.com", "u1").unwrap();
    assert_eq!(
        v.list()
            .iter()
            .map(|c| c.origin.as_str())
            .collect::<Vec<_>>(),
        vec!["https://b.com"]
    );
}
