//! Brings passwords, signed-in sessions, history, bookmarks and open tabs
//! over from another browser. Runs off the main thread; nothing leaves the
//! machine. macOS asks the user once before Ara may read the other
//! browser's Safe Storage key.

use std::path::{Path, PathBuf};

use ara_import::browsers::{browser, parse_tab_lines, tabs_script, Browser};
use ara_import::chromium::{self, Bookmark};
use ara_kernel::{TabState, Zone};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Runtime};

use crate::actions::{self, shared};

#[derive(Debug, Default, Serialize, Clone)]
pub struct Summary {
    pub browser: String,
    pub passwords: usize,
    pub cookies: usize,
    pub history: usize,
    pub bookmarks: usize,
    pub tabs: usize,
    pub pinned: usize,
    pub errors: Vec<String>,
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

/// Copies a SQLite file (and its WAL) somewhere private, since the other
/// browser may hold it open.
fn snapshot(src: &Path, tmp: &Path) -> Option<PathBuf> {
    let name = src.file_name()?;
    let dst = tmp.join(name);
    std::fs::copy(src, &dst).ok()?;
    for ext in ["-wal", "-shm"] {
        let mut s = src.as_os_str().to_owned();
        s.push(ext);
        let mut d = dst.as_os_str().to_owned();
        d.push(ext);
        let _ = std::fs::copy(PathBuf::from(s), PathBuf::from(d));
    }
    Some(dst)
}

fn open_tabs(b: &Browser) -> Result<Vec<ara_import::browsers::OpenTab>, String> {
    let out = std::process::Command::new("osascript")
        .arg("-e")
        .arg(tabs_script(b.app, b.id == "dia"))
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(parse_tab_lines(&String::from_utf8_lossy(&out.stdout)))
}

fn add_bookmarks(
    ws: &mut ara_kernel::Workspace,
    nodes: &[Bookmark],
    parent: Option<ara_kernel::FolderId>,
) -> usize {
    let space = ws.active_space;
    let mut n = 0;
    for node in nodes {
        match node {
            Bookmark::Link { name, url } => {
                let id = ws.open_tab_in(space, url, Zone::Pinned(parent), false);
                if !name.is_empty() {
                    ws.update_tab(
                        id,
                        ara_kernel::TabUpdate {
                            title: Some(name.clone()),
                            ..Default::default()
                        },
                    );
                }
                ws.mark_sleeping(id);
                n += 1;
            }
            Bookmark::Folder { name, children } => {
                let f = ws.create_folder(space, parent, name);
                n += add_bookmarks(ws, children, Some(f));
            }
        }
    }
    n
}

/// Imports everything from browser `id` ("dia", "chrome", "arc", …).
pub fn start<R: Runtime>(app: &AppHandle<R>, id: &str) {
    let Some(b) = browser(id) else { return };
    let app = app.clone();
    std::thread::spawn(move || {
        let summary = run(&app, b);
        let _ = app.emit("ara-import-done", summary);
    });
}

fn run<R: Runtime>(app: &AppHandle<R>, b: &'static Browser) -> Summary {
    let mut sum = Summary {
        browser: b.name.into(),
        ..Default::default()
    };
    let profile = home()
        .join("Library/Application Support")
        .join(b.profile_dir);
    let tmp = std::env::temp_dir().join(format!("ara-import-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&tmp);

    // Secrets: passwords and cookies need the other browser's Keychain key.
    #[cfg(target_os = "macos")]
    let key = ara_vault::browser_safe_storage(b.safe_storage.0, b.safe_storage.1)
        .map(|s| chromium::derive_key(&s));
    #[cfg(not(target_os = "macos"))]
    let key: Result<[u8; 16], String> = Err("not supported on this platform".to_string());

    match &key {
        Ok(key) => {
            let mut logins = vec![];
            for file in ["Login Data", "Login Data For Account"] {
                if let Some(p) = snapshot(&profile.join(file), &tmp) {
                    match chromium::read_logins(&p, key) {
                        Ok(l) => logins.extend(l),
                        Err(e) => sum.errors.push(format!("{file}: {e}")),
                    }
                }
            }
            if let Some(v) = crate::passwords::vault(app) {
                for l in &logins {
                    if v.save(&l.origin, &l.username, &l.password).is_ok() {
                        sum.passwords += 1;
                    }
                }
            } else if !logins.is_empty() {
                sum.errors.push("Couldn't open Ara's password store".into());
            }

            if let Some(p) = snapshot(&profile.join("Cookies"), &tmp) {
                match chromium::read_cookies(&p, key) {
                    Ok(cookies) => {
                        sum.cookies = cookies.len();
                        let profile_key = {
                            let st = shared(app);
                            let s = st.lock().unwrap();
                            s.ws.space(s.ws.active_space)
                                .and_then(|sp| s.ws.profile(sp.profile))
                                .map(|p| p.data_key.clone())
                        };
                        if let Some(k) = profile_key {
                            crate::platform::import_cookies(app, &k, cookies);
                        }
                    }
                    Err(e) => sum.errors.push(format!("Cookies: {e}")),
                }
            }
        }
        Err(e) => sum
            .errors
            .push(format!("Passwords and sign-ins need Keychain access: {e}")),
    }

    if let Some(p) = snapshot(&profile.join("History"), &tmp) {
        match chromium::read_history(&p, 20_000) {
            Ok(visits) => {
                let rows: Vec<ara_store::HistoryRow> = visits
                    .into_iter()
                    .map(|v| ara_store::HistoryRow {
                        url: v.url,
                        title: v.title,
                        visits: v.visits,
                        last_ms: v.last_visit_ms,
                    })
                    .collect();
                sum.history = rows.len();
                let st = shared(app);
                let s = st.lock().unwrap();
                if let Some(store) = &s.store {
                    let _ = store.add_visits(&rows);
                }
            }
            Err(e) => sum.errors.push(format!("History: {e}")),
        }
    }

    let bookmarks = std::fs::read_to_string(profile.join("Bookmarks"))
        .ok()
        .and_then(|j| chromium::parse_bookmarks(&j).ok())
        .unwrap_or_default();
    let tabs = open_tabs(b).unwrap_or_else(|e| {
        sum.errors.push(format!("Open tabs: {e}"));
        vec![]
    });

    let folder_name = format!("From {}", b.name);
    let (nb, nt, np) = {
        let st = shared(app);
        let mut s = st.lock().unwrap();
        s.tick();
        let existing: std::collections::HashSet<String> =
            s.ws.tabs.values().map(|t| t.url.clone()).collect();
        let nb = if bookmarks.is_empty() {
            0
        } else {
            let space = s.ws.active_space;
            let f = s.ws.create_folder(space, None, &folder_name);
            add_bookmarks(&mut s.ws, &bookmarks, Some(f))
        };
        let (mut nt, mut np) = (0, 0);
        for t in tabs.iter().filter(|t| !existing.contains(&t.url)) {
            let zone = if t.pinned {
                Zone::Favorites
            } else {
                Zone::Today
            };
            let id = s.ws.open_tab(&t.url, zone, false);
            s.ws.update_tab(
                id,
                ara_kernel::TabUpdate {
                    title: Some(t.title.clone()),
                    ..Default::default()
                },
            );
            if let Some(tab) = s.ws.tabs.get_mut(&id) {
                tab.state = TabState::Sleeping;
            }
            if t.pinned {
                np += 1;
            } else {
                nt += 1;
            }
        }
        (nb, nt, np)
    };
    sum.bookmarks = nb;
    sum.tabs = nt;
    sum.pinned = np;

    let _ = std::fs::remove_dir_all(&tmp);
    let h = app.clone();
    let _ = app.run_on_main_thread(move || actions::refresh(&h));
    sum
}
