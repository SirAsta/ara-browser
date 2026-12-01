//! Chromium-family profiles (Dia, Chrome, Arc, Brave, Edge, Vivaldi) on macOS.
//!
//! Secrets use Chromium's "v10" format: AES-128-CBC with a key derived by
//! PBKDF2-HMAC-SHA1 from the browser's "<Name> Safe Storage" Keychain
//! password, salt "saltysalt", 1003 rounds, IV of 16 spaces.

use std::path::Path;

use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};

type Dec = cbc::Decryptor<aes::Aes128>;
type Enc = cbc::Encryptor<aes::Aes128>;

const IV: [u8; 16] = [b' '; 16];
const PREFIX: &[u8] = b"v10";

#[derive(Debug, thiserror::Error)]
pub enum ImportError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Derives the AES key from a browser's Safe Storage password.
pub fn derive_key(safe_storage_secret: &str) -> [u8; 16] {
    let mut key = [0u8; 16];
    pbkdf2::pbkdf2_hmac::<sha1::Sha1>(safe_storage_secret.as_bytes(), b"saltysalt", 1003, &mut key);
    key
}

/// Decrypts a "v10" blob. Returns `None` for anything malformed.
pub fn decrypt_v10(key: &[u8; 16], blob: &[u8]) -> Option<Vec<u8>> {
    let body = blob.strip_prefix(PREFIX)?;
    if body.is_empty() || body.len() % 16 != 0 {
        return None;
    }
    Dec::new(key.into(), &IV.into())
        .decrypt_padded_vec_mut::<Pkcs7>(body)
        .ok()
}

/// Encrypts like Chromium does; used to build test fixtures.
pub fn encrypt_v10(key: &[u8; 16], plain: &[u8]) -> Vec<u8> {
    let mut out = PREFIX.to_vec();
    out.extend(Enc::new(key.into(), &IV.into()).encrypt_padded_vec_mut::<Pkcs7>(plain));
    out
}

/// Chromium timestamps count microseconds since 1601-01-01.
pub fn chrome_time_to_unix_ms(t: i64) -> u64 {
    const EPOCH_DELTA_US: i64 = 11_644_473_600_000_000;
    if t <= EPOCH_DELTA_US {
        return 0;
    }
    ((t - EPOCH_DELTA_US) / 1000) as u64
}

fn open_ro(path: &Path) -> Result<Connection, rusqlite::Error> {
    Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Login {
    /// Scheme, host and port, e.g. `https://example.com`.
    pub origin: String,
    pub username: String,
    pub password: String,
    pub last_used_ms: u64,
}

fn origin_of(url: &str) -> Option<String> {
    let (scheme, rest) = url.split_once("://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    (!host.is_empty()).then(|| format!("{scheme}://{host}"))
}

/// Saved passwords. Entries the user marked "never save" are skipped.
pub fn read_logins(path: &Path, key: &[u8; 16]) -> Result<Vec<Login>, ImportError> {
    let c = open_ro(path)?;
    let mut stmt = c.prepare(
        "SELECT origin_url, username_value, password_value, date_last_used FROM logins WHERE blacklisted_by_user = 0",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, Vec<u8>>(2)?,
            r.get::<_, i64>(3).unwrap_or(0),
        ))
    })?;
    Ok(rows
        .flatten()
        .filter_map(|(url, username, blob, used)| {
            let password = String::from_utf8(decrypt_v10(key, &blob)?).ok()?;
            Some(Login {
                origin: origin_of(&url)?,
                username,
                password,
                last_used_ms: chrome_time_to_unix_ms(used),
            })
        })
        .collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SameSite {
    Unspecified,
    None,
    Lax,
    Strict,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cookie {
    pub domain: String,
    pub name: String,
    pub value: String,
    pub path: String,
    /// `None` for session cookies.
    pub expires_unix_ms: Option<u64>,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: SameSite,
}

/// Site cookies, so signed-in sessions come along. From cookie DB version
/// 24 on, decrypted values start with a 32-byte SHA-256 of the host.
pub fn read_cookies(path: &Path, key: &[u8; 16]) -> Result<Vec<Cookie>, ImportError> {
    let c = open_ro(path)?;
    let version: i64 = c
        .query_row("SELECT value FROM meta WHERE key = 'version'", [], |r| {
            r.get::<_, String>(0)
        })
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let mut stmt = c.prepare(
        "SELECT host_key, name, value, encrypted_value, path, expires_utc, is_secure, is_httponly, samesite, has_expires FROM cookies",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, Vec<u8>>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, bool>(6)?,
            r.get::<_, bool>(7)?,
            r.get::<_, i64>(8)?,
            r.get::<_, bool>(9)?,
        ))
    })?;
    Ok(rows
        .flatten()
        .filter_map(
            |(
                domain,
                name,
                plain,
                enc,
                path,
                expires,
                secure,
                http_only,
                same_site,
                has_expires,
            )| {
                let value = if !plain.is_empty() {
                    plain
                } else {
                    let mut bytes = decrypt_v10(key, &enc)?;
                    if version >= 24 && bytes.len() >= 32 {
                        bytes.drain(..32);
                    }
                    String::from_utf8(bytes).ok()?
                };
                Some(Cookie {
                    domain,
                    name,
                    value,
                    path,
                    expires_unix_ms: has_expires
                        .then(|| chrome_time_to_unix_ms(expires))
                        .filter(|t| *t > 0),
                    secure,
                    http_only,
                    same_site: match same_site {
                        0 => SameSite::None,
                        1 => SameSite::Lax,
                        2 => SameSite::Strict,
                        _ => SameSite::Unspecified,
                    },
                })
            },
        )
        .collect())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visit {
    pub url: String,
    pub title: String,
    pub visits: u32,
    pub last_visit_ms: u64,
}

/// Browsing history, most visited first, at most `limit` entries.
pub fn read_history(path: &Path, limit: usize) -> Result<Vec<Visit>, ImportError> {
    let c = open_ro(path)?;
    let mut stmt = c.prepare(
        "SELECT url, title, visit_count, last_visit_time FROM urls WHERE hidden = 0 AND url LIKE 'http%'
         ORDER BY visit_count DESC, last_visit_time DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map([limit as i64], |r| {
        Ok(Visit {
            url: r.get(0)?,
            title: r.get(1)?,
            visits: r.get::<_, i64>(2)? as u32,
            last_visit_ms: chrome_time_to_unix_ms(r.get(3)?),
        })
    })?;
    Ok(rows.flatten().collect())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bookmark {
    Link {
        name: String,
        url: String,
    },
    Folder {
        name: String,
        children: Vec<Bookmark>,
    },
}

#[derive(Deserialize)]
struct RawNode {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    children: Vec<RawNode>,
}

fn convert(n: RawNode) -> Option<Bookmark> {
    match n.kind.as_str() {
        "url" if n.url.starts_with("http") => Some(Bookmark::Link {
            name: n.name,
            url: n.url,
        }),
        "folder" => {
            let children: Vec<Bookmark> = n.children.into_iter().filter_map(convert).collect();
            (!children.is_empty()).then_some(Bookmark::Folder {
                name: n.name,
                children,
            })
        }
        _ => None,
    }
}

/// Parses a Chromium `Bookmarks` file into its non-empty top-level folders.
pub fn parse_bookmarks(json: &str) -> Result<Vec<Bookmark>, ImportError> {
    #[derive(Deserialize)]
    struct File {
        roots: std::collections::BTreeMap<String, serde_json::Value>,
    }
    let f: File = serde_json::from_str(json)?;
    let mut out = vec![];
    for key in ["bookmark_bar", "other", "synced"] {
        if let Some(v) = f.roots.get(key) {
            if let Ok(n) = serde_json::from_value::<RawNode>(v.clone()) {
                out.extend(convert(n));
            }
        }
    }
    Ok(out)
}

/// Site icons for `page_urls`, as PNG data URLs, from a Chromium `Favicons`
/// file. Prefers 32–64px bitmaps, then the largest.
pub fn read_favicons(
    path: &Path,
    page_urls: &[String],
) -> Result<std::collections::HashMap<String, String>, ImportError> {
    use base64::Engine as _;
    let c = open_ro(path)?;
    let mut stmt = c.prepare(
        "SELECT b.image_data FROM icon_mapping m JOIN favicon_bitmaps b ON b.icon_id = m.icon_id
         WHERE m.page_url = ?1
         ORDER BY CASE WHEN b.width BETWEEN 32 AND 64 THEN 0 ELSE 1 END, b.width DESC LIMIT 1",
    )?;
    let mut out = std::collections::HashMap::new();
    for url in page_urls {
        if let Ok(bytes) = stmt.query_row([url], |r| r.get::<_, Vec<u8>>(0)) {
            if !bytes.is_empty() {
                out.insert(
                    url.clone(),
                    format!(
                        "data:image/png;base64,{}",
                        base64::engine::general_purpose::STANDARD.encode(bytes)
                    ),
                );
            }
        }
    }
    Ok(out)
}
