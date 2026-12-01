//! Local-first persistence. State lives in one SQLite file in the user's
//! data directory. Nothing here talks to a network.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use ara_kernel::Workspace;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Serialize};

pub const SCHEMA_VERSION: i64 = 1;

#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// One visited page.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HistoryRow {
    pub url: String,
    pub title: String,
    pub visits: u32,
    pub last_ms: u64,
}

pub struct Store {
    conn: Connection,
    path: PathBuf,
}

fn init(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "PRAGMA journal_mode=WAL;
         PRAGMA synchronous=NORMAL;
         CREATE TABLE IF NOT EXISTS state (k TEXT PRIMARY KEY, v TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS history (url TEXT PRIMARY KEY, title TEXT NOT NULL, visits INTEGER NOT NULL, last_ms INTEGER NOT NULL);
         CREATE INDEX IF NOT EXISTS history_rank ON history (visits DESC, last_ms DESC);",
    )?;
    let v: i64 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if v < SCHEMA_VERSION {
        conn.pragma_update(None, "user_version", SCHEMA_VERSION)?;
    }
    conn.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))
        .and_then(|ok| {
            if ok == "ok" {
                Ok(())
            } else {
                Err(rusqlite::Error::InvalidQuery)
            }
        })
}

impl Store {
    /// Opens (or creates) the store. A file that isn't a healthy database is
    /// renamed to `<name>.corrupt-<unix-ts>` and a fresh one is created.
    pub fn open(path: &Path) -> Result<Store, StoreError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let attempt = Connection::open(path).and_then(|c| init(&c).map(|_| c));
        let conn = match attempt {
            Ok(c) => c,
            Err(_) => {
                let ts = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                std::fs::rename(path, path.with_file_name(format!("{name}.corrupt-{ts}")))?;
                for ext in ["-wal", "-shm"] {
                    let _ = std::fs::remove_file(path.with_file_name(format!("{name}{ext}")));
                }
                let c = Connection::open(path)?;
                init(&c)?;
                c
            }
        };
        Ok(Store {
            conn,
            path: path.to_path_buf(),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn put_raw(&self, key: &str, value: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO state (k, v) VALUES (?1, ?2) ON CONFLICT(k) DO UPDATE SET v = excluded.v",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_raw(&self, key: &str) -> Option<String> {
        self.conn
            .query_row("SELECT v FROM state WHERE k = ?1", params![key], |r| {
                r.get(0)
            })
            .optional()
            .ok()
            .flatten()
    }

    pub fn put<T: Serialize>(&self, key: &str, value: &T) -> Result<(), StoreError> {
        self.put_raw(key, &serde_json::to_string(value)?)
    }

    /// Reads a value; missing or unparseable values read as `None`.
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_str(&self.get_raw(key)?).ok()
    }

    /// Counts a visit to `url` now.
    pub fn record_visit(&self, url: &str, title: &str) -> Result<(), StoreError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        self.conn.execute(
            "INSERT INTO history (url, title, visits, last_ms) VALUES (?1, ?2, 1, ?3)
             ON CONFLICT(url) DO UPDATE SET visits = visits + 1, last_ms = excluded.last_ms,
               title = CASE WHEN excluded.title = '' THEN title ELSE excluded.title END",
            params![url, title, now],
        )?;
        Ok(())
    }

    /// Merges visits imported from another browser. Idempotent: importing
    /// the same history twice keeps the larger count rather than doubling.
    pub fn add_visits(&self, rows: &[HistoryRow]) -> Result<(), StoreError> {
        let tx = self.conn.unchecked_transaction()?;
        {
            let mut stmt = tx.prepare(
                "INSERT INTO history (url, title, visits, last_ms) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(url) DO UPDATE SET visits = MAX(visits, excluded.visits), last_ms = MAX(last_ms, excluded.last_ms),
                   title = CASE WHEN excluded.title = '' THEN title ELSE excluded.title END",
            )?;
            for r in rows {
                stmt.execute(params![r.url, r.title, r.visits, r.last_ms as i64])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn clear_history(&self) -> Result<(), StoreError> {
        self.conn.execute("DELETE FROM history", [])?;
        Ok(())
    }

    /// The most visited pages, most visited first.
    pub fn top_history(&self, limit: usize) -> Vec<HistoryRow> {
        let Ok(mut stmt) = self.conn.prepare("SELECT url, title, visits, last_ms FROM history ORDER BY visits DESC, last_ms DESC LIMIT ?1")
        else {
            return vec![];
        };
        stmt.query_map(params![limit as i64], |r| {
            Ok(HistoryRow {
                url: r.get(0)?,
                title: r.get(1)?,
                visits: r.get::<_, i64>(2)? as u32,
                last_ms: r.get::<_, i64>(3)? as u64,
            })
        })
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default()
    }

    pub fn save_workspace(&self, w: &Workspace) -> Result<(), StoreError> {
        self.put("workspace", w)
    }

    /// Loads the saved workspace. A value that no longer parses is copied to
    /// `workspace.corrupt-<unix-ts>` first, so a fallback never destroys it.
    pub fn load_workspace(&self) -> Option<Workspace> {
        let raw = self.get_raw("workspace")?;
        match serde_json::from_str::<Workspace>(&raw) {
            Ok(mut w) => {
                w.repair();
                Some(w)
            }
            Err(_) => {
                let ts = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_millis())
                    .unwrap_or(0);
                let _ = self.put_raw(&format!("workspace.corrupt-{ts}"), &raw);
                None
            }
        }
    }

    pub fn keys_with_prefix(&self, prefix: &str) -> Vec<String> {
        let Ok(mut stmt) = self
            .conn
            .prepare("SELECT k FROM state WHERE substr(k, 1, length(?1)) = ?1 ORDER BY k")
        else {
            return vec![];
        };
        stmt.query_map(params![prefix], |r| r.get::<_, String>(0))
            .map(|rows| rows.flatten().collect())
            .unwrap_or_default()
    }
}
