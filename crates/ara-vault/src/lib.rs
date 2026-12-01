//! Ara's password store. Each password is sealed with AES-256-GCM before it
//! touches disk; the key never does — on macOS it lives in the Keychain.

use std::path::Path;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum VaultError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error("encryption failed")]
    Crypto,
    #[error("keychain: {0}")]
    Keychain(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Credential {
    pub origin: String,
    pub username: String,
    pub password: String,
}

/// A saved login without its password, for lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Saved {
    pub origin: String,
    pub username: String,
    pub updated_ms: u64,
}

pub struct Vault {
    conn: Connection,
    cipher: Aes256Gcm,
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl Vault {
    pub fn open(path: &Path, key: [u8; 32]) -> Result<Vault, VaultError> {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS logins (
               origin TEXT NOT NULL, username TEXT NOT NULL, secret BLOB NOT NULL,
               updated_ms INTEGER NOT NULL, PRIMARY KEY (origin, username));",
        )?;
        Ok(Vault {
            conn,
            cipher: Aes256Gcm::new(&key.into()),
        })
    }

    fn seal(&self, plain: &str) -> Result<Vec<u8>, VaultError> {
        let mut nonce = [0u8; 12];
        getrandom::fill(&mut nonce).map_err(|_| VaultError::Crypto)?;
        let mut out = nonce.to_vec();
        out.extend(
            self.cipher
                .encrypt(Nonce::from_slice(&nonce), plain.as_bytes())
                .map_err(|_| VaultError::Crypto)?,
        );
        Ok(out)
    }

    fn open_secret(&self, blob: &[u8]) -> Option<String> {
        if blob.len() < 13 {
            return None;
        }
        let (nonce, body) = blob.split_at(12);
        String::from_utf8(self.cipher.decrypt(Nonce::from_slice(nonce), body).ok()?).ok()
    }

    /// Saves or updates the password for (origin, username).
    pub fn save(&self, origin: &str, username: &str, password: &str) -> Result<(), VaultError> {
        let secret = self.seal(password)?;
        self.conn.execute(
            "INSERT INTO logins (origin, username, secret, updated_ms) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(origin, username) DO UPDATE SET secret = excluded.secret, updated_ms = excluded.updated_ms",
            params![origin, username, secret, now_ms() as i64],
        )?;
        Ok(())
    }

    /// Logins for exactly this origin (scheme + host + port), newest first.
    /// Entries that don't decrypt with this key are skipped.
    pub fn find(&self, origin: &str) -> Vec<Credential> {
        let Ok(mut stmt) = self.conn.prepare(
            "SELECT username, secret FROM logins WHERE origin = ?1 ORDER BY updated_ms DESC",
        ) else {
            return vec![];
        };
        stmt.query_map(params![origin], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?))
        })
        .map(|rows| {
            rows.flatten()
                .filter_map(|(username, blob)| {
                    Some(Credential {
                        origin: origin.into(),
                        username,
                        password: self.open_secret(&blob)?,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
    }

    pub fn list(&self) -> Vec<Saved> {
        let Ok(mut stmt) = self
            .conn
            .prepare("SELECT origin, username, updated_ms FROM logins ORDER BY origin, username")
        else {
            return vec![];
        };
        stmt.query_map([], |r| {
            Ok(Saved {
                origin: r.get(0)?,
                username: r.get(1)?,
                updated_ms: r.get::<_, i64>(2)? as u64,
            })
        })
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default()
    }

    pub fn delete(&self, origin: &str, username: &str) -> Result<(), VaultError> {
        self.conn.execute(
            "DELETE FROM logins WHERE origin = ?1 AND username = ?2",
            params![origin, username],
        )?;
        Ok(())
    }
}

/// The vault key, created on first use and kept in the macOS Keychain under
/// "Ara Safe Storage".
#[cfg(target_os = "macos")]
pub fn keychain_key() -> Result<[u8; 32], VaultError> {
    use security_framework::passwords::{get_generic_password, set_generic_password};
    const SERVICE: &str = "Ara Safe Storage";
    const ACCOUNT: &str = "Ara";
    if let Ok(bytes) = get_generic_password(SERVICE, ACCOUNT) {
        if let Ok(key) = <[u8; 32]>::try_from(bytes.as_slice()) {
            return Ok(key);
        }
    }
    let mut key = [0u8; 32];
    getrandom::fill(&mut key).map_err(|_| VaultError::Crypto)?;
    set_generic_password(SERVICE, ACCOUNT, &key)
        .map_err(|e| VaultError::Keychain(e.to_string()))?;
    Ok(key)
}

/// Reads another browser's Safe Storage password (macOS asks the user once).
#[cfg(target_os = "macos")]
pub fn browser_safe_storage(service: &str, account: &str) -> Result<String, VaultError> {
    use security_framework::passwords::get_generic_password;
    let bytes =
        get_generic_password(service, account).map_err(|e| VaultError::Keychain(e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| VaultError::Keychain(e.to_string()))
}
