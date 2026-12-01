//! Tauri commands invoked by the chrome UI (main window, overlay, Little Windows).

use ara_command::{rank, ArchiveEntry, CommandEntry, Context, Item, TabEntry};
use ara_kernel::{FolderId, NodeRef, Settings, SpaceId, TabId, Zone};
use tauri::{AppHandle, Runtime};

use crate::actions::{self, shared, with};
use crate::layout::Rect;
use crate::little;
use crate::state::Overlay;

type R = tauri::Wry;

#[tauri::command]
pub fn state(app: AppHandle<R>) -> serde_json::Value {
    {
        let st = shared(&app);
        st.lock().unwrap().last_payload.clear();
    }
    actions::refresh(&app);
    let st = shared(&app);
    let s = st.lock().unwrap();
    serde_json::from_str(&s.last_payload).unwrap_or_default()
}

#[tauri::command]
pub fn set_viewport(app: AppHandle<R>, rect: Rect, window: Rect) {
    let first = {
        let st = shared(&app);
        let mut s = st.lock().unwrap();
        if s.viewport == rect && s.window == window {
            return;
        }
        let first = s.viewport.w <= 1.0 || s.viewport.h <= 1.0;
        s.viewport = rect;
        s.window = window;
        if s.chrome_ready_ms.is_none() {
            s.chrome_ready_ms = crate::BOOT.get().map(|b| b.elapsed().as_millis() as u64);
            if std::env::var_os("ARA_TRACE").is_some() {
                eprintln!("trace: chrome ready {:?} ms", s.chrome_ready_ms);
            }
        }
        first
    };
    // Called every frame while the sidebar animates: only move the pages.
    if first {
        actions::refresh(&app);
    } else {
        actions::relayout(&app);
    }
}

#[tauri::command]
pub fn traffic_lights(app: AppHandle<R>, visible: bool) {
    use tauri::Manager;
    if let Some(w) = app.get_window(crate::engine::MAIN) {
        crate::platform::set_traffic_lights_visible(&w, visible);
    }
}

pub fn command_list() -> Vec<CommandEntry> {
    [
        ("split", "Split view with next tab", Some("⌃⇧=")),
        ("unsplit", "Close split", None),
        ("little", "New Little Window", Some("⌥⌘N")),
        ("copy-clean", "Copy clean URL", Some("⇧⌘C")),
        ("toggle-sidebar", "Toggle sidebar", Some("⌘S")),
        ("focus", "Focus mode", Some("⇧⌘F")),
        ("pin", "Pin tab", Some("⌘D")),
        ("favorite", "Add to Favorites", None),
        ("clear-today", "Clear Today", Some("⇧⌘K")),
        ("zap", "Zap an element on this page", None),
        ("relax", "Allow ads and trackers on this site", None),
        ("new-space", "New Space", None),
        ("placement-left", "Tabs on the left", None),
        ("placement-right", "Tabs on the right", None),
        ("placement-top", "Tabs on top", None),
        ("placement-bottom", "Tabs on the bottom", None),
        ("theme-light", "Light theme", None),
        ("theme-dark", "Dark theme", None),
        ("theme-system", "System theme", None),
        ("reopen", "Reopen closed tab", Some("⇧⌘T")),
        (
            "import-dia",
            "Import from Dia (passwords, sign-ins, tabs, history)",
            None,
        ),
        ("import-chrome", "Import from Chrome", None),
        ("import-arc", "Import from Arc", None),
        ("import-brave", "Import from Brave", None),
    ]
    .into_iter()
    .map(|(id, title, sc)| CommandEntry {
        id: id.into(),
        title: title.into(),
        shortcut: sc.map(String::from),
    })
    .collect()
}

#[tauri::command]
pub fn cmd_query(app: AppHandle<R>, q: String) -> Vec<Item> {
    let ctx = {
        let st = shared(&app);
        let s = st.lock().unwrap();
        let mut tabs: Vec<&ara_kernel::Tab> = s.ws.tabs.values().collect();
        tabs.sort_by_key(|t| std::cmp::Reverse(t.last_active_ms));
        Context {
            tabs: tabs
                .into_iter()
                .map(|t| TabEntry {
                    id: t.id.0,
                    title: t.display_title().to_string(),
                    url: t.url.clone(),
                    space: s
                        .ws
                        .space(t.space)
                        .map(|sp| sp.name.clone())
                        .unwrap_or_default(),
                })
                .collect(),
            history: s
                .store
                .as_ref()
                .map(|st| st.top_history(3000))
                .unwrap_or_default()
                .into_iter()
                .map(|h| ara_command::HistoryEntry {
                    url: h.url,
                    title: h.title,
                })
                .collect(),
            archive: s
                .ws
                .archive
                .iter()
                .take(300)
                .enumerate()
                .map(|(index, a)| ArchiveEntry {
                    index,
                    title: a.tab.display_title().into(),
                    url: a.tab.url.clone(),
                })
                .collect(),
            site_searches: ara_url::default_site_searches(),
            search_template: s.ws.settings.search_template.clone(),
            commands: command_list(),
        }
    };
    rank(&q, &ctx)
}

#[tauri::command]
pub fn cmd_run(app: AppHandle<R>, item: serde_json::Value, replace: bool) {
    let kind = item.get("kind").and_then(|k| k.as_str()).unwrap_or("");
    let s = |k: &str| {
        item.get(k)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    match kind {
        "navigate" | "search" | "siteSearch" | "history" => {
            actions::open_url(&app, &s("url"), replace, false)
        }
        "switchTab" => {
            if let Some(id) = item.get("id").and_then(|v| v.as_u64()) {
                with(&app, |st| {
                    st.overlay = Overlay::None;
                    st.ws.activate(TabId(id));
                });
            }
        }
        "openArchived" => {
            if let Some(i) = item.get("index").and_then(|v| v.as_u64()) {
                with(&app, |st| {
                    st.overlay = Overlay::None;
                    st.ws.restore_archived(i as usize);
                });
            }
        }
        "command" => {
            actions::set_overlay(&app, Overlay::None);
            crate::menu::run_action(&app, &s("id"));
        }
        _ => {}
    }
}

#[tauri::command]
pub fn open_input(app: AppHandle<R>, text: String, replace: bool) {
    actions::open_input(&app, &text, replace);
}

#[tauri::command]
pub fn new_tab(app: AppHandle<R>) {
    actions::new_tab(&app);
}

#[tauri::command]
pub fn thumbnails(
    app: AppHandle<R>,
    urls: Vec<String>,
) -> std::collections::HashMap<String, String> {
    actions::thumbnails(&app, &urls)
}

#[tauri::command]
pub fn prerender(app: AppHandle<R>, input: String) {
    actions::prerender(&app, &input);
}

#[tauri::command]
pub fn cancel_prerender(app: AppHandle<R>) {
    actions::cancel_prerender(&app);
}

#[tauri::command]
pub fn warm(app: AppHandle<R>, tab: u64) {
    actions::warm(&app, TabId(tab));
}

#[tauri::command]
pub fn prewarm(app: AppHandle<R>) {
    actions::prewarm(&app);
}

#[tauri::command]
pub fn open_settings(app: AppHandle<R>) {
    with(&app, |s| {
        s.overlay = Overlay::None;
        s.ws.open_settings();
    });
}

#[tauri::command]
pub fn delete_password(app: AppHandle<R>, origin: String, username: String) {
    if let Some(v) = crate::passwords::vault(&app) {
        let _ = v.delete(&origin, &username);
    }
}

#[tauri::command]
pub fn relaxed_sites(app: AppHandle<R>) -> Vec<String> {
    shared(&app)
        .lock()
        .unwrap()
        .shield
        .relaxed_hosts()
        .cloned()
        .collect()
}

#[tauri::command]
pub fn unrelax_site(app: AppHandle<R>, host: String) {
    with(&app, |s| s.shield.unrelax(&host));
    crate::platform::update_content_rules(&app);
}

#[tauri::command]
pub fn clear_history(app: AppHandle<R>) {
    let st = shared(&app);
    let s = st.lock().unwrap();
    if let Some(store) = &s.store {
        let _ = store.clear_history();
    }
}

/// Stores an AI provider key in the password vault (Keychain-protected).
#[tauri::command]
pub fn set_ai_key(app: AppHandle<R>, provider: String, key: String) {
    if let Some(v) = crate::passwords::vault(&app) {
        let origin = format!("ara://ai/{provider}");
        if key.trim().is_empty() {
            let _ = v.delete(&origin, "api-key");
        } else {
            let _ = v.save(&origin, "api-key", key.trim());
        }
    }
}

#[tauri::command]
pub fn has_ai_key(app: AppHandle<R>, provider: String) -> bool {
    crate::passwords::vault(&app)
        .is_some_and(|v| !v.find(&format!("ara://ai/{provider}")).is_empty())
}

/// Connects GitHub with a pasted token, or the GitHub CLI's login when `token` is empty.
#[tauri::command]
pub fn github_connect(app: AppHandle<R>, token: Option<String>) -> Result<(), String> {
    let t = match token.filter(|t| !t.trim().is_empty()) {
        Some(t) => t,
        None => crate::github::token_from_cli()
            .ok_or("GitHub CLI isn't signed in. Paste a token instead.")?,
    };
    crate::github::set_token(&app, Some(&t));
    crate::github::refresh(&app);
    Ok(())
}

#[tauri::command]
pub fn github_disconnect(app: AppHandle<R>) {
    crate::github::set_token(&app, None);
    crate::github::refresh(&app);
}

#[tauri::command]
pub fn github_refresh(app: AppHandle<R>) {
    crate::github::refresh(&app);
}

#[tauri::command]
pub fn import_browser(app: AppHandle<R>, browser: String) {
    crate::import::start(&app, &browser);
}

#[tauri::command]
pub fn save_login(app: AppHandle<R>, save: bool) {
    crate::passwords::answer(&app, save);
}

#[tauri::command]
pub fn passwords(app: AppHandle<R>) -> Vec<ara_vault::Saved> {
    crate::passwords::list(&app)
}

#[tauri::command]
pub fn close_overlay(app: AppHandle<R>) {
    actions::set_overlay(&app, Overlay::None);
}

#[tauri::command]
pub fn open_command_bar(app: AppHandle<R>, replace: bool) {
    actions::open_command_bar(&app, replace);
}

#[tauri::command]
pub fn activate(app: AppHandle<R>, tab: u64) {
    with(&app, |s| s.ws.activate(TabId(tab)));
}

#[tauri::command]
pub fn close_tab(app: AppHandle<R>, tab: u64) {
    with(&app, |s| s.ws.close_tab(TabId(tab)));
}

#[tauri::command]
pub fn reset_tab(app: AppHandle<R>, tab: u64) {
    actions::reset_tab(&app, TabId(tab));
}

#[tauri::command]
pub fn rename_tab(app: AppHandle<R>, tab: u64, name: Option<String>) {
    with(&app, |s| s.ws.rename_tab(TabId(tab), name));
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "lowercase", tag = "zone")]
pub enum ZoneArg {
    Favorites,
    Pinned { folder: Option<u64> },
    Today,
}

impl From<ZoneArg> for Zone {
    fn from(z: ZoneArg) -> Zone {
        match z {
            ZoneArg::Favorites => Zone::Favorites,
            ZoneArg::Pinned { folder } => Zone::Pinned(folder.map(FolderId)),
            ZoneArg::Today => Zone::Today,
        }
    }
}

#[tauri::command]
pub fn move_tab(
    app: AppHandle<R>,
    tab: u64,
    to: ZoneArg,
    index: Option<usize>,
) -> Result<(), String> {
    with(&app, |s| {
        s.ws.move_node(
            NodeRef::Tab(TabId(tab)),
            to.into(),
            index.unwrap_or(usize::MAX),
        )
    })
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn move_folder(
    app: AppHandle<R>,
    folder: u64,
    parent: Option<u64>,
    index: Option<usize>,
) -> Result<(), String> {
    with(&app, |s| {
        s.ws.move_node(
            NodeRef::Folder(FolderId(folder)),
            Zone::Pinned(parent.map(FolderId)),
            index.unwrap_or(usize::MAX),
        )
    })
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn move_tab_to_space(app: AppHandle<R>, tab: u64, space: u64) {
    with(&app, |s| s.ws.move_tab_to_space(TabId(tab), SpaceId(space)));
}

#[tauri::command]
pub fn create_folder(app: AppHandle<R>, parent: Option<u64>, name: String) -> u64 {
    with(&app, |s| {
        let sp = s.ws.active_space;
        s.ws.create_folder(sp, parent.map(FolderId), &name).0
    })
}

#[tauri::command]
pub fn rename_folder(app: AppHandle<R>, folder: u64, name: String) {
    with(&app, |s| s.ws.rename_folder(FolderId(folder), &name));
}

#[tauri::command]
pub fn delete_folder(app: AppHandle<R>, folder: u64) {
    with(&app, |s| s.ws.delete_folder(FolderId(folder)));
}

#[tauri::command]
pub fn toggle_folder(app: AppHandle<R>, folder: u64, collapsed: bool) {
    with(&app, |s| {
        s.ws.set_folder_collapsed(FolderId(folder), collapsed)
    });
}

#[tauri::command]
pub fn switch_space(app: AppHandle<R>, space: u64) {
    with(&app, |s| s.ws.switch_space(SpaceId(space)));
}

/// Moves to the next (`delta` = 1) or previous (-1) Space, wrapping around.
#[tauri::command]
pub fn step_space(app: AppHandle<R>, delta: i64) {
    with(&app, |s| {
        let n = s.ws.spaces.len() as i64;
        if let Some(i) = s.ws.spaces.iter().position(|sp| sp.id == s.ws.active_space) {
            let next = ((i as i64 + delta).rem_euclid(n)) as usize;
            let id = s.ws.spaces[next].id;
            s.ws.switch_space(id);
        }
    });
}

#[tauri::command]
pub fn add_space(app: AppHandle<R>, name: String, own_profile: bool) -> u64 {
    with(&app, |s| {
        let profile = if own_profile {
            s.ws.add_profile(&name)
        } else {
            s.ws.space(s.ws.active_space)
                .map(|sp| sp.profile)
                .unwrap_or(s.ws.profiles[0].id)
        };
        let id = s.ws.add_space(&name, profile);
        s.ws.switch_space(id);
        id.0
    })
}

#[tauri::command]
pub fn update_space(
    app: AppHandle<R>,
    space: u64,
    name: Option<String>,
    icon: Option<String>,
    accent: Option<String>,
) {
    with(&app, |s| {
        s.ws.update_space(SpaceId(space), name, icon, accent)
    });
}

#[tauri::command]
pub fn remove_space(app: AppHandle<R>, space: u64) -> Result<(), String> {
    with(&app, |s| s.ws.remove_space(SpaceId(space))).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn nav(app: AppHandle<R>, action: String) {
    match action.as_str() {
        "back" => actions::history(&app, -1),
        "forward" => actions::history(&app, 1),
        "reload" => actions::reload(&app),
        _ => {}
    }
}

/// Merges a partial settings object into the current settings.
#[tauri::command]
pub fn set_settings(app: AppHandle<R>, patch: serde_json::Value) -> Result<(), String> {
    with(&app, |s| {
        let mut cur = serde_json::to_value(&s.ws.settings).map_err(|e| e.to_string())?;
        if let (Some(obj), Some(p)) = (cur.as_object_mut(), patch.as_object()) {
            for (k, v) in p {
                obj.insert(k.clone(), v.clone());
            }
        }
        s.ws.settings = serde_json::from_value::<Settings>(cur).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn set_focus_mode(app: AppHandle<R>, on: bool) {
    with(&app, |s| s.focus_mode = on);
}

#[tauri::command]
pub fn split_with(app: AppHandle<R>, tab: u64) -> Result<(), String> {
    with(&app, |s| {
        let active = s.ws.active_tab().ok_or("no active tab")?;
        s.ws.split(active, TabId(tab))
            .map(|_| ())
            .map_err(|e| e.to_string())
    })
}

#[tauri::command]
pub fn unsplit(app: AppHandle<R>, tab: u64) {
    with(&app, |s| s.ws.unsplit_pane(TabId(tab)));
}

#[tauri::command]
pub fn restore_archived(app: AppHandle<R>, index: usize) {
    with(&app, |s| {
        s.ws.restore_archived(index);
    });
}

#[tauri::command]
pub fn clear_today(app: AppHandle<R>) {
    with(&app, |s| {
        let sp = s.ws.active_space;
        s.ws.clear_today(sp)
    });
}

#[tauri::command]
pub fn peek_promote(app: AppHandle<R>) {
    let url = app.get_webview_url_of(crate::engine::PEEK);
    actions::set_overlay(&app, Overlay::None);
    if let Some(u) = url {
        actions::open_url(&app, &u, false, false);
    }
}

#[tauri::command]
pub fn peek_to_little(app: AppHandle<R>) {
    let url = app.get_webview_url_of(crate::engine::PEEK);
    actions::set_overlay(&app, Overlay::None);
    little::open(&app, url);
}

#[tauri::command]
pub fn shield_relax(app: AppHandle<R>) {
    actions::toggle_relax(&app);
}

#[tauri::command]
pub fn shield_zap(app: AppHandle<R>) {
    actions::start_zap(&app);
}

#[tauri::command]
pub fn little_open(app: AppHandle<R>, url: Option<String>) {
    little::open(&app, url);
}

#[tauri::command]
pub fn little_navigate(app: AppHandle<R>, label: String, text: String) {
    let template = shared(&app)
        .lock()
        .unwrap()
        .ws
        .settings
        .search_template
        .clone();
    if let Some(u) = actions::resolve_input(&text, &template) {
        little::navigate(&app, &label, &u);
    }
}

#[tauri::command]
pub fn little_promote(app: AppHandle<R>, label: String) {
    little::promote(&app, &label);
}

#[tauri::command]
pub fn little_nav(app: AppHandle<R>, label: String, delta: i32) {
    little::history(&app, &label, delta);
}

trait WebviewUrlOf {
    fn get_webview_url_of(&self, label: &str) -> Option<String>;
}

impl<RT: Runtime> WebviewUrlOf for AppHandle<RT> {
    fn get_webview_url_of(&self, label: &str) -> Option<String> {
        use tauri::Manager;
        self.get_webview(label)
            .and_then(|w| w.url().ok())
            .map(|u| u.to_string())
    }
}

#[derive(serde::Serialize)]
pub struct SiteSearchInfo {
    keyword: String,
    name: String,
}

#[tauri::command]
pub fn site_searches() -> Vec<SiteSearchInfo> {
    ara_url::default_site_searches()
        .into_iter()
        .map(|s| SiteSearchInfo {
            keyword: s.keyword,
            name: s.name,
        })
        .collect()
}
