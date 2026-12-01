//! High-level browser actions shared by commands, menu items and page
//! callbacks. Every action mutates state under the lock, releases it, and
//! then calls [`refresh`] to bring webviews in line with the kernel.

use ara_kernel::{TabId, TabState, TabUpdate, UiState, Zone};
use ara_rules::OpenAs;
use ara_url::{classify_input, clean_url, search_url, Input};
use serde::Serialize;
use tauri::webview::WebviewBuilder;
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, Runtime, WebviewUrl};

use crate::engine::{self, Engine, TauriEngine, MAIN, OVERLAY, PEEK};
use crate::layout::{centered, split_rects, Rect};
use crate::page::{self, PageMessage};
use crate::state::{Overlay, Shared};
use std::time::{Duration, Instant};

/// Height of the Peek frame header drawn by the overlay.
const PEEK_BAR: f64 = 36.0;

#[derive(Serialize)]
struct ShieldInfo {
    host: Option<String>,
    relaxed: bool,
}

#[derive(Serialize)]
struct GithubInfo<'a> {
    connected: bool,
    error: Option<&'a str>,
    prs: &'a [crate::github::Pr],
}

#[derive(Serialize)]
struct Payload<'a> {
    load: Option<crate::state::LoadTiming>,
    github: GithubInfo<'a>,
    state: UiState,
    overlay: &'a Overlay,
    focus_mode: bool,
    shield: ShieldInfo,
    viewport: Rect,
}

enum Op {
    Create {
        tab: TabId,
        url: String,
        profile: ara_kernel::Profile,
        init: String,
        rect: Rect,
    },
    Show(TabId, Rect),
    Hide(TabId),
    Destroy(TabId),
    Eval(TabId, String),
}

pub fn shared<R: Runtime>(app: &AppHandle<R>) -> tauri::State<'_, Shared> {
    app.state::<Shared>()
}

/// Runs `f` against the app state, then refreshes webviews and the UI.
pub fn with<R: Runtime, T>(app: &AppHandle<R>, f: impl FnOnce(&mut crate::state::App) -> T) -> T {
    let out = {
        let st = shared(app);
        let mut s = st.lock().unwrap();
        s.tick();
        f(&mut s)
    };
    refresh(app);
    out
}

/// Brings webviews in line with the kernel and pushes state to the chrome.
pub fn refresh<R: Runtime>(app: &AppHandle<R>) {
    let mut ops = Vec::new();
    let (payload, overlay, peek_rect) = {
        let st = shared(app);
        let mut s = st.lock().unwrap();

        let gone: Vec<TabId> = s
            .live
            .iter()
            .filter(|t| {
                s.ws.tab(**t)
                    .is_none_or(|x| x.state == TabState::Sleeping || x.is_internal())
            })
            .copied()
            .collect();
        for t in gone {
            s.live.remove(&t);
            s.pinned_hosts.remove(&t);
            ops.push(Op::Destroy(t));
        }

        // New Tab pages are drawn by the chrome; they never get a webview.
        let visible: Vec<TabId> = if s.viewport.w > 1.0 && s.viewport.h > 1.0 {
            s.ws.on_screen()
                .into_iter()
                .filter(|t| !s.ws.tab(*t).is_some_and(|x| x.is_internal()))
                .collect()
        } else {
            vec![]
        };
        let rects = split_rects(s.viewport, visible.len());
        for (t, r) in visible.iter().zip(rects) {
            if s.live.contains(t) {
                ops.push(Op::Show(*t, r));
            } else if let (Some(tab), Some(profile)) =
                (s.ws.tab(*t).cloned(), s.ws.profile_of_tab(*t).cloned())
            {
                let init = page::pinned_host_script(tab.home_url.as_deref());
                s.pinned_hosts.insert(*t, tab.home_url.clone());
                ops.push(Op::Create {
                    tab: *t,
                    url: tab.url,
                    profile,
                    init,
                    rect: r,
                });
                s.live.insert(*t);
            }
        }
        // Pages for tabs the pointer is resting on load hidden, so a click shows them at once.
        let warm: Vec<TabId> = s.warm.drain().collect();
        for t in warm {
            if s.live.contains(&t) || visible.contains(&t) {
                continue;
            }
            if let (Some(tab), Some(profile)) =
                (s.ws.tab(t).cloned(), s.ws.profile_of_tab(t).cloned())
            {
                if tab.is_internal() {
                    continue;
                }
                let init = page::pinned_host_script(tab.home_url.as_deref());
                s.pinned_hosts.insert(t, tab.home_url.clone());
                ops.push(Op::Create {
                    tab: t,
                    url: tab.url,
                    profile,
                    init,
                    rect: s.viewport,
                });
                s.live.insert(t);
            }
        }
        let hidden: Vec<TabId> = s
            .live
            .iter()
            .filter(|t| !visible.contains(t))
            .copied()
            .collect();
        ops.extend(hidden.into_iter().map(Op::Hide));

        let stale: Vec<(TabId, Option<String>)> = s
            .live
            .iter()
            .filter_map(|t| {
                let home = s.ws.tab(*t)?.home_url.clone();
                (s.pinned_hosts.get(t) != Some(&home)).then_some((*t, home))
            })
            .collect();
        for (t, home) in stale {
            ops.push(Op::Eval(t, page::pinned_host_script(home.as_deref())));
            s.pinned_hosts.insert(t, home);
        }

        let host = s.active_host();
        fill_default_favicons(&mut s);
        let load = s.ws.active_tab().and_then(|t| s.loads.get(&t).copied());
        let payload = serde_json::to_string(&Payload {
            github: GithubInfo {
                connected: s.github_connected,
                error: s.github_error.as_deref(),
                prs: &s.prs,
            },
            load,
            state: s.ws.snapshot(),
            overlay: &s.overlay,
            focus_mode: s.focus_mode,
            shield: ShieldInfo {
                relaxed: host.as_deref().is_some_and(|h| s.shield.is_relaxed(h)),
                host,
            },
            viewport: s.viewport,
        })
        .unwrap_or_default();
        let changed = payload != s.last_payload;
        if changed {
            s.last_payload = payload.clone();
        }
        (
            changed.then_some(payload),
            s.overlay.clone(),
            centered(s.viewport, 0.94),
        )
    };

    let engine = TauriEngine { app: app.clone() };
    for op in ops {
        match op {
            Op::Create {
                tab,
                url,
                profile,
                init,
                rect,
            } => {
                if let Err(e) = engine.create(tab, &url, &profile, &init, rect) {
                    eprintln!("ara: failed to create tab {}: {e}", tab.0);
                }
            }
            Op::Show(t, r) => {
                engine.set_bounds(t, r);
                engine.show(t);
            }
            Op::Hide(t) => engine.hide(t),
            Op::Destroy(t) => engine.destroy(t),
            Op::Eval(t, js) => engine.eval(t, &js),
        }
    }

    sync_overlay(app, &overlay, peek_rect);
    if let Some(p) = payload {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&p) {
            let _ = app.emit("ara-state", v);
        }
    }
}

/// Moves on-screen pages to the current viewport without rebuilding any
/// state. Cheap enough to run every animation frame.
pub fn relayout<R: Runtime>(app: &AppHandle<R>) {
    let placed: Vec<(TabId, Rect)> = {
        let st = shared(app);
        let s = st.lock().unwrap();
        let visible: Vec<TabId> =
            s.ws.on_screen()
                .into_iter()
                .filter(|t| s.live.contains(t))
                .collect();
        let rects = split_rects(s.viewport, visible.len());
        visible.into_iter().zip(rects).collect()
    };
    let engine = TauriEngine { app: app.clone() };
    for (t, r) in placed {
        engine.set_bounds(t, r);
    }
}

fn sync_overlay<R: Runtime>(app: &AppHandle<R>, overlay: &Overlay, peek_rect: Rect) {
    let Some(window) = app.get_window(MAIN) else {
        return;
    };
    let size = window
        .inner_size()
        .ok()
        .zip(window.scale_factor().ok())
        .map(|(s, f)| s.to_logical::<f64>(f))
        .unwrap_or(tauri::LogicalSize::new(1200.0, 800.0));

    let peek_url = match overlay {
        Overlay::Peek { url } => Some(url.clone()),
        _ => None,
    };
    let existing_peek = app.get_webview(PEEK);
    match (&peek_url, &existing_peek) {
        (None, Some(wv)) => {
            let _ = wv.close();
        }
        (Some(url), None) => {
            let profile = {
                let st = shared(app);
                let s = st.lock().unwrap();
                s.ws.space(s.ws.active_space)
                    .and_then(|sp| s.ws.profile(sp.profile))
                    .cloned()
            };
            if let Some(profile) = profile {
                ensure_overlay(app, &window, size);
                if let Ok(b) = engine::page_builder(
                    app,
                    PEEK.into(),
                    url,
                    &profile,
                    "window.__araPeek = true;",
                ) {
                    if let Ok(wv) = window.add_child(
                        b,
                        LogicalPosition::new(peek_rect.x, peek_rect.y + PEEK_BAR),
                        LogicalSize::new(peek_rect.w, peek_rect.h - PEEK_BAR),
                    ) {
                        crate::platform::style_page(&wv);
                        let _ = wv.set_focus();
                    }
                }
            }
        }
        _ => {}
    }

    match overlay {
        Overlay::None => {
            if let Some(o) = app.get_webview(OVERLAY) {
                let _ = o.hide();
            }
        }
        _ => {
            ensure_overlay(app, &window, size);
            if let Some(o) = app.get_webview(OVERLAY) {
                let _ = o.set_size(size);
                let _ = o.show();
                crate::platform::bring_to_front(&o);
                if let Some(p) = app.get_webview(PEEK) {
                    crate::platform::bring_to_front(&p);
                } else {
                    let _ = o.set_focus();
                }
            }
        }
    }
}

fn ensure_overlay<R: Runtime>(
    app: &AppHandle<R>,
    window: &tauri::Window<R>,
    size: LogicalSize<f64>,
) {
    if app.get_webview(OVERLAY).is_some() {
        return;
    }
    let b = WebviewBuilder::new(OVERLAY, WebviewUrl::App("index.html#overlay".into()))
        .transparent(true)
        .auto_resize();
    if let Ok(wv) = window.add_child(b, LogicalPosition::new(0.0, 0.0), size) {
        crate::platform::guard_webview(&wv);
        let _ = wv.set_focus();
    }
}

fn host_of(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()?
        .host_str()
        .map(|h| h.trim_start_matches("www.").to_string())
}

/// Gives every web tab an icon right away: the one we last saw for its
/// host, or the site's /favicon.ico until the page tells us better.
fn fill_default_favicons(s: &mut crate::state::App) {
    let missing: Vec<(TabId, String)> =
        s.ws.tabs
            .values()
            .filter(|t| t.favicon.is_none() && t.url.starts_with("http"))
            .map(|t| (t.id, t.url.clone()))
            .collect();
    for (id, url) in missing {
        let guess = host_of(&url)
            .and_then(|h| s.favicons.get(&h).cloned())
            .or_else(|| {
                url::Url::parse(&url)
                    .ok()
                    .map(|u| format!("{}/favicon.ico", u.origin().ascii_serialization()))
            });
        s.ws.update_tab(
            id,
            TabUpdate {
                favicon: guess,
                ..Default::default()
            },
        );
    }
}

// ----- navigation --------------------------------------------------------

/// Turns Command Bar text into a URL: a URL as typed, or a search.
pub fn resolve_input(text: &str, search_template: &str) -> Option<String> {
    match classify_input(text)? {
        Input::Url(u) => Some(u.to_string()),
        Input::Search(q) => Some(search_url(search_template, &q).to_string()),
    }
}

/// Opens `url` in a new Today tab (or the current tab when `replace`),
/// honouring Air Traffic Control rules.
pub fn open_url<R: Runtime>(app: &AppHandle<R>, url: &str, replace: bool, background: bool) {
    let (on_new_tab, routed) = {
        let st = shared(app);
        let s = st.lock().unwrap();
        let ntp =
            s.ws.active_tab()
                .and_then(|t| s.ws.tab(t))
                .is_none_or(|t| t.is_new_tab());
        let routed = url::Url::parse(url)
            .ok()
            .is_some_and(|u| s.router.route(&u).is_some());
        (ntp, routed)
    };
    if !background && !routed && (!replace || on_new_tab) && adopt_prerender(app, url) {
        return;
    }
    cancel_prerender(app);
    let mut navigate: Option<(TabId, String)> = None;
    let mut little: Option<String> = None;
    with(app, |s| {
        s.overlay = Overlay::None;
        let routed = url::Url::parse(url)
            .ok()
            .and_then(|u| s.router.route(&u).cloned());
        if let Some(rule) = routed {
            match rule.open_as {
                OpenAs::LittleWindow => little = Some(url.to_string()),
                OpenAs::Peek => s.overlay = Overlay::Peek { url: url.into() },
                OpenAs::Tab => {
                    let space = ara_kernel::SpaceId(rule.space);
                    let id =
                        s.ws.open_tab_in(space, url, Zone::Today, !(background || rule.background));
                    s.nav_start.insert(id, Instant::now());
                }
            }
            return;
        }
        match (replace, s.ws.active_tab()) {
            (true, Some(t)) => {
                let target = s.ws.open_from(t, url);
                s.nav_start.insert(target, Instant::now());
                if target == t && s.live.contains(&t) {
                    navigate = Some((t, url.to_string()));
                }
            }
            _ => {
                let id = s.ws.open_tab(url, Zone::Today, !background);
                s.nav_start.insert(id, Instant::now());
            }
        }
    });
    if let Some((t, u)) = navigate {
        TauriEngine { app: app.clone() }.navigate(t, &u);
    }
    focus_active(app);
    if let Some(u) = little {
        crate::little::open(app, Some(u));
    }
}

/// Starts loading `input`'s destination in a hidden page under a reserved
/// tab id. Replaces any earlier pre-load.
pub fn prerender<R: Runtime>(app: &AppHandle<R>, input: &str) {
    let template = shared(app)
        .lock()
        .unwrap()
        .ws
        .settings
        .search_template
        .clone();
    if let Some(url) = resolve_input(input, &template).filter(|u| u.starts_with("http")) {
        preload_url(app, url);
    }
}

/// [`prewarm`] on the next run-loop turn, so the New Tab or Command Bar
/// appears first and the warm-up never delays it.
pub fn prewarm_soon<R: Runtime>(app: &AppHandle<R>) {
    // Called on the main thread, run_on_main_thread would run inline; posting
    // from another thread queues it behind the current turn instead.
    let app = app.clone();
    std::thread::spawn(move || {
        let h = app.clone();
        let _ = app.run_on_main_thread(move || prewarm(&h));
    });
}

/// Opens a hidden page on the search engine's home as soon as the user
/// starts a search, so DNS, TLS and a web process are ready before they type.
pub fn prewarm<R: Runtime>(app: &AppHandle<R>) {
    let home = {
        let st = shared(app);
        let s = st.lock().unwrap();
        if s.prerender.is_some() {
            return;
        }
        url::Url::parse(&s.ws.settings.search_template.replace("{q}", ""))
            .ok()
            .map(|u| format!("{}/", u.origin().ascii_serialization()))
    };
    if let Some(h) = home {
        preload_url(app, h);
    }
}

/// Loads `url` in the single hidden pre-load page, reusing it (and its
/// warm connection and process) when it already exists.
fn preload_url<R: Runtime>(app: &AppHandle<R>, url: String) {
    enum Plan {
        Navigate(TabId),
        Create(TabId, ara_kernel::Profile, Rect, Option<TabId>),
    }
    let plan = {
        let st = shared(app);
        let mut s = st.lock().unwrap();
        if !s.ws.settings.preload {
            return;
        }
        let Some(profile) =
            s.ws.space(s.ws.active_space)
                .and_then(|sp| s.ws.profile(sp.profile))
                .cloned()
        else {
            return;
        };
        match s.prerender.as_mut() {
            Some(p) if p.url == url => return,
            Some(p) if p.profile == profile.data_key => {
                p.url = url.clone();
                p.finished = false;
                Plan::Navigate(p.tab)
            }
            _ => {
                let old = s.prerender.take().map(|p| p.tab);
                let id = s.ws.reserve_tab_id();
                s.prerender = Some(crate::state::Prerender {
                    tab: id,
                    url: url.clone(),
                    finished: false,
                    profile: profile.data_key.clone(),
                });
                Plan::Create(id, profile, s.viewport, old)
            }
        }
    };
    let engine = TauriEngine { app: app.clone() };
    match plan {
        Plan::Navigate(id) => engine.navigate(id, &url),
        Plan::Create(id, profile, rect, old) => {
            if let Some(o) = old {
                engine.destroy(o);
            }
            if engine.create(id, &url, &profile, "", rect).is_ok() {
                // Created and hidden in the same run-loop turn, so it never flashes.
                engine.hide(id);
            }
        }
    }
}

pub fn cancel_prerender<R: Runtime>(app: &AppHandle<R>) {
    let old = shared(app).lock().unwrap().prerender.take();
    if let Some(p) = old {
        TauriEngine { app: app.clone() }.destroy(p.tab);
    }
}

/// If a pre-loaded page matches `url`, turns it into the active tab and
/// returns true.
fn adopt_prerender<R: Runtime>(app: &AppHandle<R>, url: &str) -> bool {
    let enter = Instant::now();
    let adopted = {
        let st = shared(app);
        let mut s = st.lock().unwrap();
        let profile =
            s.ws.space(s.ws.active_space)
                .and_then(|sp| s.ws.profile(sp.profile))
                .map(|p| p.data_key.clone());
        match s.prerender.take() {
            // Even when the URL differs, the warm page (process + connection)
            // is faster than a new one: point it at the URL and use it.
            Some(mut p) if Some(&p.profile) == profile.as_ref() => {
                let retarget = p.url != url;
                if retarget {
                    p.finished = false;
                }
                s.tick();
                s.overlay = Overlay::None;
                let id = s.ws.open_reserved(p.tab, url);
                s.live.insert(id);
                s.pinned_hosts.insert(id, None);
                if p.finished {
                    s.loads.insert(
                        id,
                        crate::state::LoadTiming {
                            tab: id.0,
                            ..Default::default()
                        },
                    );
                    s.nav_start.remove(&id);
                } else {
                    s.nav_start.insert(id, enter);
                }
                Some((id, p.finished))
            }
            other => {
                s.prerender = other;
                None
            }
        }
    };
    let Some((id, finished)) = adopted else {
        return false;
    };
    refresh(app);
    if finished {
        let ms = enter.elapsed().as_millis() as u64;
        if let Some(l) = shared(app).lock().unwrap().loads.get_mut(&id) {
            l.total_ms = ms;
        }
        refresh(app);
    }
    poll(app, id);
    focus_active(app);
    true
}

/// Loads a sleeping tab's page in the background (pointer is resting on it).
pub fn warm<R: Runtime>(app: &AppHandle<R>, tab: TabId) {
    let go = {
        let st = shared(app);
        let mut s = st.lock().unwrap();
        let sleeping = s.ws.tab(tab).is_some_and(|t| !t.is_internal()) && !s.live.contains(&tab);
        if sleeping {
            if let Some(t) = s.ws.tabs.get_mut(&tab) {
                t.state = ara_kernel::TabState::Live;
            }
            s.warm.insert(tab);
        }
        sleeping
    };
    if go {
        refresh(app);
    }
}

pub fn open_input<R: Runtime>(app: &AppHandle<R>, text: &str, replace: bool) {
    let template = shared(app)
        .lock()
        .unwrap()
        .ws
        .settings
        .search_template
        .clone();
    if let Some(u) = resolve_input(text, &template) {
        open_url(app, &u, replace, false);
    }
}

pub fn active_tab<R: Runtime>(app: &AppHandle<R>) -> Option<TabId> {
    shared(app).lock().unwrap().ws.active_tab()
}

pub fn history<R: Runtime>(app: &AppHandle<R>, delta: i32) {
    if let Some(t) = active_tab(app) {
        TauriEngine { app: app.clone() }.history(t, delta);
    }
}

pub fn reload<R: Runtime>(app: &AppHandle<R>) {
    if let Some(t) = active_tab(app) {
        TauriEngine { app: app.clone() }.reload(t);
    }
}

pub fn reset_tab<R: Runtime>(app: &AppHandle<R>, tab: TabId) {
    let url = with(app, |s| {
        let url = s.ws.reset_to_home(tab);
        url.filter(|_| s.live.contains(&tab))
    });
    if let Some(u) = url {
        TauriEngine { app: app.clone() }.navigate(tab, &u);
    }
}

pub fn clean_active_url<R: Runtime>(app: &AppHandle<R>) -> Option<String> {
    let raw = shared(app).lock().unwrap().active_url()?;
    let u = url::Url::parse(&raw).ok()?;
    Some(clean_url(&u).to_string())
}

pub fn set_overlay<R: Runtime>(app: &AppHandle<R>, overlay: Overlay) {
    let closing = overlay == Overlay::None;
    if closing {
        cancel_prerender(app);
    }
    {
        let st = shared(app);
        st.lock().unwrap().overlay = overlay;
    }
    refresh(app);
    if closing {
        focus_active(app);
    }
}

/// Gives keyboard focus back to the page after an overlay closes.
pub fn focus_active<R: Runtime>(app: &AppHandle<R>) {
    if let Some(t) = active_tab(app) {
        TauriEngine { app: app.clone() }.focus(t);
    }
}

/// Opens the New Tab page (reusing an untouched one) and focuses its search.
pub fn new_tab<R: Runtime>(app: &AppHandle<R>) {
    with(app, |s| {
        s.overlay = Overlay::None;
        s.ws.open_new_tab();
    });
    prewarm_soon(app);
    let _ = app.emit("ara-ntp-focus", ());
}

pub fn open_command_bar<R: Runtime>(app: &AppHandle<R>, replace: bool) {
    let prefill = if replace {
        shared(app).lock().unwrap().active_url().unwrap_or_default()
    } else {
        String::new()
    };
    set_overlay(app, Overlay::Command { prefill, replace });
    if !replace {
        prewarm_soon(app);
    }
    let _ = app.emit("ara-command-focus", ());
}

// ----- shield ------------------------------------------------------------

pub fn toggle_relax<R: Runtime>(app: &AppHandle<R>) {
    let tab = with(app, |s| {
        let host = s.active_host()?;
        if s.shield.is_relaxed(&host) {
            s.shield.unrelax(&host);
        } else {
            s.shield.relax(&host);
        }
        s.ws.active_tab()
    });
    crate::platform::update_content_rules(app);
    if let Some(t) = tab {
        TauriEngine { app: app.clone() }.reload(t);
    }
}

pub fn start_zap<R: Runtime>(app: &AppHandle<R>) {
    if let Some(t) = active_tab(app) {
        shared(app)
            .lock()
            .unwrap()
            .guard
            .start_zap(&engine::tab_label(t));
        TauriEngine { app: app.clone() }.eval(t, page::ZAP_SCRIPT);
    }
}

fn inject_cosmetics<R: Runtime>(app: &AppHandle<R>, tab: TabId, url: &str) {
    let css = shared(app).lock().unwrap().shield.cosmetic_css(url);
    if !css.is_empty() {
        TauriEngine { app: app.clone() }.eval(tab, &page::cosmetic_script(&css));
    }
}

// ----- page callbacks ------------------------------------------------------

fn source_tab(label: &str) -> Option<TabId> {
    engine::tab_of_label(label)
}

pub fn page_message<R: Runtime>(app: &AppHandle<R>, label: &str, msg: PageMessage) {
    let accepted = shared(app)
        .lock()
        .unwrap()
        .guard
        .accept(label, &msg, crate::state::now_ms());
    if !accepted {
        return;
    }
    match msg {
        PageMessage::Peek(url) => set_overlay(app, Overlay::Peek { url }),
        PageMessage::ClosePeek => set_overlay(app, Overlay::None),
        PageMessage::Open { url, background } => {
            if label == PEEK {
                set_overlay(app, Overlay::None);
            }
            open_url(app, &url, false, background);
        }
        PageMessage::Zap(selector) => {
            let tab = source_tab(label);
            with(app, |s| {
                let host = tab
                    .and_then(|t| s.ws.tab(t))
                    .and_then(|t| url::Url::parse(&t.url).ok())
                    .and_then(|u| u.host_str().map(String::from));
                if let Some(h) = host {
                    s.shield.zap(&h, &selector);
                }
            });
        }
    }
}

pub fn page_title<R: Runtime>(app: &AppHandle<R>, label: &str, title: String) {
    if let Some(t) = source_tab(label) {
        with(app, |s| {
            s.ws.update_tab(
                t,
                TabUpdate {
                    title: Some(title),
                    ..Default::default()
                },
            )
        });
    } else if label.starts_with("little-") {
        let _ = app.emit(
            "ara-little",
            serde_json::json!({ "label": label, "title": title }),
        );
    }
}

pub fn page_started<R: Runtime>(app: &AppHandle<R>, label: &str, url: &str) {
    if let Some(t) = source_tab(label) {
        inject_cosmetics(app, t, url);
        shared(app)
            .lock()
            .unwrap()
            .nav_start
            .entry(t)
            .or_insert_with(Instant::now);
        // Title and icon usually exist well before the load event; ask early.
        for ms in [250u64, 700, 1500] {
            let app = app.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(ms));
                let h = app.clone();
                let _ = app.run_on_main_thread(move || poll(&h, t));
            });
        }
        with(app, |s| {
            s.ws.update_tab(
                t,
                TabUpdate {
                    url: Some(url.into()),
                    ..Default::default()
                },
            )
        });
    } else if label == PEEK || label.starts_with("little-") {
        if let Some(wv) = app.get_webview(label) {
            let css = shared(app).lock().unwrap().shield.cosmetic_css(url);
            let _ = wv.eval(page::cosmetic_script(&css));
        }
    }
}

pub fn page_finished<R: Runtime>(app: &AppHandle<R>, label: &str, url: &str) {
    if let Some(t) = source_tab(label) {
        {
            let st = shared(app);
            let mut s = st.lock().unwrap();
            if let Some(p) = s.prerender.as_mut().filter(|p| p.tab == t) {
                p.finished = true;
                s.nav_start.remove(&t);
                return;
            }
        }
        inject_cosmetics(app, t, url);
        {
            let st = shared(app);
            let mut s = st.lock().unwrap();
            if let Some(start) = s.nav_start.remove(&t) {
                let total = start.elapsed().as_millis() as u64;
                let e = s.loads.entry(t).or_default();
                *e = crate::state::LoadTiming {
                    tab: t.0,
                    total_ms: total,
                    ..Default::default()
                };
            }
        }
        poll(app, t);
        schedule_thumbnail(app, t, url.to_string());
        if url.starts_with("http") {
            let st = shared(app);
            let s = st.lock().unwrap();
            let title = s.ws.tab(t).map(|x| x.title.clone()).unwrap_or_default();
            if let Some(store) = &s.store {
                let _ = store.record_visit(url, &title);
            }
        }
    } else if label.starts_with("little-") {
        let _ = app.emit(
            "ara-little",
            serde_json::json!({ "label": label, "url": url }),
        );
    }
}

/// Reads url/title/favicon/audio state from a live page.
pub fn poll<R: Runtime>(app: &AppHandle<R>, tab: TabId) {
    let Some(wv) = app.get_webview(&engine::tab_label(tab)) else {
        return;
    };
    // The init script baked in at creation goes stale once a live tab is
    // (un)pinned, so every poll re-asserts the pinned host for the current document.
    let home = shared(app)
        .lock()
        .unwrap()
        .ws
        .tab(tab)
        .and_then(|x| x.home_url.clone());
    let script = format!(
        "{}\n{}",
        page::pinned_host_script(home.as_deref()),
        page::POLL_SCRIPT
    );
    let app2 = app.clone();
    let _ = wv.eval_with_callback(script, move |raw| {
        let Some(f) = page::parse_facts(&raw) else {
            return;
        };
        if f.pw || f.l.is_some() {
            let app_pw = app2.clone();
            let facts = f.clone();
            let _ = app2.run_on_main_thread(move || {
                crate::passwords::on_page(&app_pw, tab, &facts.u, &facts)
            });
        }
        let changed = {
            let st = shared(&app2);
            let mut s = st.lock().unwrap();
            if !f.f.is_empty() && !f.f.ends_with("/favicon.ico") {
                if let Some(h) = host_of(&f.u) {
                    s.favicons.insert(h, f.f.clone());
                }
            }
            let mut timing_changed = false;
            if let (Some(fp), Some(e)) = (f.fp, s.loads.get_mut(&tab)) {
                if e.paint_ms == 0 && !e.instant {
                    // Click → first paint: the wait before navigation started plus the page's own first paint.
                    let lead = match f.n {
                        Some([_, _, load]) if e.total_ms > 0 => {
                            e.total_ms.saturating_sub(load as u64)
                        }
                        _ => 0,
                    };
                    e.paint_ms = (lead + fp as u64).max(1);
                    timing_changed = true;
                }
            }
            if let (Some([ttfb, dcl, load]), Some(e)) = (f.n, s.loads.get_mut(&tab)) {
                if e.load_ms == 0 && !e.instant {
                    e.ttfb_ms = ttfb as u64;
                    e.dcl_ms = dcl as u64;
                    e.load_ms = load as u64;
                    timing_changed = true;
                }
            }
            timing_changed
                || s.ws.tab(tab).is_some_and(|t| {
                    t.url != f.u
                        || t.title != f.t
                        || t.audible != f.a
                        || t.favicon.as_deref().unwrap_or("") != f.f
                })
        };
        if changed {
            let app3 = app2.clone();
            let _ = app2.run_on_main_thread(move || {
                with(&app3, |s| {
                    s.ws.update_tab(
                        tab,
                        TabUpdate {
                            url: Some(f.u),
                            title: Some(f.t),
                            favicon: Some(f.f),
                            audible: Some(f.a),
                        },
                    )
                })
            });
        }
    });
}

/// Periodic housekeeping: poll visible pages, archive stale Today tabs,
/// put idle tabs to sleep, and save.
pub fn housekeeping<R: Runtime>(app: &AppHandle<R>, tick: u64) {
    let watch: Vec<TabId> = {
        let st = shared(app);
        let s = st.lock().unwrap();
        let mut v = s.ws.on_screen();
        v.extend(
            s.live
                .iter()
                .filter(|t| s.ws.tab(**t).is_some_and(|x| x.audible)),
        );
        v
    };
    for t in watch {
        poll(app, t);
    }
    if tick.is_multiple_of(15) {
        with(app, |s| {
            s.ws.archive_sweep();
            for t in s.ws.sleep_candidates() {
                s.ws.mark_sleeping(t);
            }
        });
    }
    let st = shared(app);
    st.lock().unwrap().persist();
}

fn thumb_path(dir: &std::path::Path, url: &str) -> std::path::PathBuf {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in url.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    dir.join(format!("{h:016x}.jpg"))
}

/// Saves a small preview of the page for the New Tab page's Recent cards.
fn schedule_thumbnail<R: Runtime>(app: &AppHandle<R>, tab: TabId, url: String) {
    let Some(dir) = shared(app).lock().unwrap().thumbs_dir.clone() else {
        return;
    };
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(900));
        let h = app.clone();
        let _ = app.run_on_main_thread(move || {
            if let Some(wv) = h.get_webview(&engine::tab_label(tab)) {
                let path = thumb_path(&dir, &url);
                crate::platform::snapshot_jpeg(&wv, 520.0, move |bytes| {
                    let _ = std::fs::create_dir_all(path.parent().unwrap_or(&path));
                    let _ = std::fs::write(&path, bytes);
                });
            }
        });
    });
}

/// Page previews as data URLs, for URLs that have one.
pub fn thumbnails<R: Runtime>(
    app: &AppHandle<R>,
    urls: &[String],
) -> std::collections::HashMap<String, String> {
    use base64::Engine as _;
    let Some(dir) = shared(app).lock().unwrap().thumbs_dir.clone() else {
        return Default::default();
    };
    urls.iter()
        .filter_map(|u| {
            let bytes = std::fs::read(thumb_path(&dir, u)).ok()?;
            Some((
                u.clone(),
                format!(
                    "data:image/jpeg;base64,{}",
                    base64::engine::general_purpose::STANDARD.encode(bytes)
                ),
            ))
        })
        .collect()
}
