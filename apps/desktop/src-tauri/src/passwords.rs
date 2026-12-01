//! The password vault, opened on first use (so the Keychain is only touched
//! when passwords are actually needed), plus autofill and save prompts.

use std::sync::{Mutex, MutexGuard, OnceLock};

use ara_vault::Vault;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};

static VAULT: OnceLock<Option<Mutex<Vault>>> = OnceLock::new();

fn data_dir<R: Runtime>(app: &AppHandle<R>) -> Option<std::path::PathBuf> {
    std::env::var_os("ARA_DATA_DIR")
        .map(Into::into)
        .or_else(|| app.path().app_data_dir().ok())
}

/// Tests use a fixed key instead of the Keychain.
fn test_key() -> Option<[u8; 32]> {
    let seed = std::env::var("ARA_VAULT_TEST_KEY").ok()?;
    let mut k = [0u8; 32];
    for (i, b) in seed.bytes().cycle().take(32).enumerate() {
        k[i] = b;
    }
    Some(k)
}

#[cfg(target_os = "macos")]
fn key<R: Runtime>(_app: &AppHandle<R>) -> Option<[u8; 32]> {
    test_key().or_else(|| ara_vault::keychain_key().ok())
}

/// Off macOS the key sits in a private file next to the vault until those
/// platforms get their own secret stores.
#[cfg(not(target_os = "macos"))]
fn key<R: Runtime>(app: &AppHandle<R>) -> Option<[u8; 32]> {
    if let Some(k) = test_key() {
        return Some(k);
    }
    let path = data_dir(app)?.join("vault.key");
    if let Ok(b) = std::fs::read(&path) {
        return <[u8; 32]>::try_from(b.as_slice()).ok();
    }
    let mut k = [0u8; 32];
    for (i, b) in k.iter_mut().enumerate() {
        *b = (std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .ok()?
            .as_nanos()
            >> (i % 16)) as u8
            ^ i as u8;
    }
    std::fs::write(&path, k).ok()?;
    Some(k)
}

pub fn vault<R: Runtime>(app: &AppHandle<R>) -> Option<MutexGuard<'static, Vault>> {
    VAULT
        .get_or_init(|| {
            let dir = data_dir(app)?;
            Vault::open(&dir.join("passwords.db"), key(app)?)
                .ok()
                .map(Mutex::new)
        })
        .as_ref()
        .and_then(|m| m.lock().ok())
}

/// A login waiting for the user to say "Save".
#[derive(Debug, Clone)]
pub struct Pending {
    pub origin: String,
    pub username: String,
    pub password: String,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);

#[derive(Serialize, Clone)]
struct Prompt {
    origin: String,
    username: String,
    update: bool,
}

/// Called with what a page reported: arms autofill when it shows a login
/// form we have a password for, and offers to save a login it submitted.
pub fn on_page<R: Runtime>(
    app: &AppHandle<R>,
    tab: ara_kernel::TabId,
    page_url: &str,
    facts: &crate::page::PageFacts,
) {
    let Some(origin) = url::Url::parse(page_url)
        .ok()
        .map(|u| u.origin().ascii_serialization())
    else {
        return;
    };
    if !origin.starts_with("http") {
        return;
    }
    if let Some(raw) = &facts.l {
        if let Ok(l) = serde_json::from_str::<crate::page::SubmittedLogin>(raw) {
            if l.o == origin && !l.p.is_empty() {
                let known = vault(app).map(|v| v.find(&origin)).unwrap_or_default();
                let same = known.iter().any(|c| c.username == l.u && c.password == l.p);
                if !same {
                    let update = known.iter().any(|c| c.username == l.u);
                    *PENDING.lock().unwrap() = Some(Pending {
                        origin: origin.clone(),
                        username: l.u.clone(),
                        password: l.p,
                    });
                    let _ = app.emit(
                        "ara-save-login",
                        Prompt {
                            origin: origin.clone(),
                            username: l.u,
                            update,
                        },
                    );
                }
            }
        }
    }
    if facts.pw {
        let creds = vault(app).map(|v| v.find(&origin)).unwrap_or_default();
        if let Some(c) = creds.first() {
            TabEngine(app).eval(tab, &crate::page::autofill_script(&c.username, &c.password));
        }
    }
}

struct TabEngine<'a, R: Runtime>(&'a AppHandle<R>);
impl<R: Runtime> TabEngine<'_, R> {
    fn eval(&self, tab: ara_kernel::TabId, js: &str) {
        if let Some(wv) = self.0.get_webview(&crate::engine::tab_label(tab)) {
            let _ = wv.eval(js);
        }
    }
}

/// The user's answer to the save prompt.
pub fn answer<R: Runtime>(app: &AppHandle<R>, save: bool) {
    let pending = PENDING.lock().unwrap().take();
    if let (true, Some(p)) = (save, pending) {
        if let Some(v) = vault(app) {
            let _ = v.save(&p.origin, &p.username, &p.password);
        }
    }
}

pub fn list<R: Runtime>(app: &AppHandle<R>) -> Vec<ara_vault::Saved> {
    vault(app)
        .map(|v| v.list())
        .unwrap_or_default()
        .into_iter()
        .filter(|s| !s.origin.starts_with("ara://"))
        .collect()
}

/// Self-test hook: the username waiting in the save prompt, if any.
pub fn pending_username() -> Option<String> {
    PENDING.lock().unwrap().as_ref().map(|p| p.username.clone())
}
