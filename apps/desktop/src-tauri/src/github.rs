//! Pull Requests in the sidebar: the user's newest open PRs from GitHub.
//! The token lives in Ara's encrypted vault; requests go only to GitHub.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Runtime};

use crate::actions::{self, shared};

const VAULT_ORIGIN: &str = "ara://github";
const VAULT_USER: &str = "token";
const SEARCH: &str = "https://api.github.com/search/issues?q=is%3Apr+is%3Aopen+involves%3A%40me+archived%3Afalse&sort=updated&order=desc&per_page=20";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pr {
    pub title: String,
    pub url: String,
    pub repo: String,
    pub number: u64,
    pub author: String,
    pub draft: bool,
    pub updated: String,
}

#[derive(Deserialize)]
struct SearchResponse {
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    title: String,
    html_url: String,
    number: u64,
    repository_url: String,
    #[serde(default)]
    draft: bool,
    updated_at: String,
    user: User,
}

#[derive(Deserialize)]
struct User {
    login: String,
}

/// Parses GitHub's issue-search response into PRs, newest first.
pub fn parse_search(json: &str) -> Option<Vec<Pr>> {
    let r: SearchResponse = serde_json::from_str(json).ok()?;
    Some(
        r.items
            .into_iter()
            .map(|i| Pr {
                repo: i
                    .repository_url
                    .trim_start_matches("https://api.github.com/repos/")
                    .to_string(),
                title: i.title,
                url: i.html_url,
                number: i.number,
                author: i.user.login,
                draft: i.draft,
                updated: i.updated_at,
            })
            .collect(),
    )
}

/// A non-secret flag, so launching Ara doesn't open the Keychain-protected
/// vault unless GitHub was actually connected.
fn flagged<R: Runtime>(app: &AppHandle<R>) -> bool {
    shared(app)
        .lock()
        .unwrap()
        .store
        .as_ref()
        .and_then(|s| s.get::<bool>("github.connected"))
        .unwrap_or(false)
}

fn set_flag<R: Runtime>(app: &AppHandle<R>, on: bool) {
    if let Some(s) = shared(app).lock().unwrap().store.as_ref() {
        let _ = s.put("github.connected", &on);
    }
}

pub fn token<R: Runtime>(app: &AppHandle<R>) -> Option<String> {
    if !flagged(app) {
        return None;
    }
    crate::passwords::vault(app)?
        .find(VAULT_ORIGIN)
        .into_iter()
        .next()
        .map(|c| c.password)
}

pub fn set_token<R: Runtime>(app: &AppHandle<R>, token: Option<&str>) {
    if let Some(v) = crate::passwords::vault(app) {
        match token.map(str::trim).filter(|t| !t.is_empty()) {
            Some(t) => {
                let _ = v.save(VAULT_ORIGIN, VAULT_USER, t);
            }
            None => {
                let _ = v.delete(VAULT_ORIGIN, VAULT_USER);
            }
        }
    }
    set_flag(app, token.is_some_and(|t| !t.trim().is_empty()));
}

/// Uses the GitHub CLI's login, when the user asks to connect that way.
pub fn token_from_cli() -> Option<String> {
    let out = std::process::Command::new("gh")
        .args(["auth", "token"])
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
        .filter(|t| !t.is_empty())
}

fn fetch(token: &str) -> Result<Vec<Pr>, String> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .new_agent();
    let mut res = agent
        .get(SEARCH)
        .header("Authorization", &format!("Bearer {token}"))
        .header("Accept", "application/vnd.github+json")
        .header("User-Agent", "Ara-Browser")
        .call()
        .map_err(|e| e.to_string())?;
    let body = res.body_mut().read_to_string().map_err(|e| e.to_string())?;
    parse_search(&body).ok_or_else(|| "unexpected response from GitHub".into())
}

/// Refreshes the PR list in the background and pushes it to the sidebar.
pub fn refresh<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    std::thread::spawn(move || {
        let Some(t) = token(&app) else {
            let h = app.clone();
            let _ = app.run_on_main_thread(move || {
                actions::with(&h, |s| {
                    s.github_connected = false;
                    s.prs.clear();
                })
            });
            return;
        };
        let result = fetch(&t);
        let h = app.clone();
        let _ = app.run_on_main_thread(move || {
            actions::with(&h, |s| {
                s.github_connected = true;
                match result {
                    Ok(prs) => {
                        s.prs = prs;
                        s.github_error = None;
                    }
                    Err(e) => s.github_error = Some(e),
                }
            })
        });
    });
}

/// Keeps PRs fresh every two minutes while Ara runs.
pub fn start_polling<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        refresh(&app);
        std::thread::sleep(Duration::from_secs(120));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_search_results() {
        let json = r#"{"total_count":1,"items":[{"title":"Add commerce flow","html_url":"https://github.com/acme/app/pull/5",
            "number":5,"repository_url":"https://api.github.com/repos/acme/app","draft":true,
            "updated_at":"2026-12-01T10:00:00Z","user":{"login":"sam"}}]}"#;
        let prs = parse_search(json).unwrap();
        assert_eq!(prs.len(), 1);
        assert_eq!(prs[0].repo, "acme/app");
        assert_eq!(prs[0].number, 5);
        assert!(prs[0].draft);
        assert!(parse_search("{\"message\":\"Bad credentials\"}").is_none());
    }
}
