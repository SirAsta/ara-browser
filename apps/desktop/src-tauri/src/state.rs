//! Shell state shared between commands, menu actions and page callbacks.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Instant;
use std::time::{SystemTime, UNIX_EPOCH};

use ara_kernel::{TabId, Workspace};
use ara_rules::{Router, Rule};
use ara_shield::Shield;
use ara_store::Store;
use serde::{Deserialize, Serialize};

use crate::layout::Rect;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Overlay {
    #[default]
    None,
    /// The Command Bar. `replace` means Enter navigates the current tab (⌘L).
    Command { prefill: String, replace: bool },
    /// A link preview over the current page.
    Peek { url: String },
}

pub struct App {
    pub ws: Workspace,
    pub store: Option<Store>,
    pub shield: Shield,
    pub rules: Vec<Rule>,
    pub router: Router,
    /// Content area in window coordinates, reported by the chrome UI.
    pub viewport: Rect,
    /// Window size in logical pixels.
    pub window: Rect,
    /// Tabs that currently own a webview.
    pub live: HashSet<TabId>,
    /// Pinned host last told to each live page.
    pub pinned_hosts: HashMap<TabId, Option<String>>,
    pub overlay: Overlay,
    pub focus_mode: bool,
    pub dirty: bool,
    pub last_payload: String,
    pub little_seq: u32,
    pub guard: crate::page::PageGuard,
    /// Best known icon per host, so new tabs show one immediately.
    pub favicons: HashMap<String, String>,
    /// When the current navigation in each tab began (user action or load start).
    pub nav_start: HashMap<TabId, Instant>,
    /// Last measured page load per tab, shown in the toolbar.
    pub loads: HashMap<TabId, LoadTiming>,
    /// Where page previews for the New Tab page are kept.
    pub thumbs_dir: Option<std::path::PathBuf>,
    /// Milliseconds from process start until the chrome first laid itself out.
    pub chrome_ready_ms: Option<u64>,
    /// A page being loaded in the background while the user types.
    pub prerender: Option<Prerender>,
    /// Sleeping tabs the pointer is resting on; their pages load in the background.
    pub warm: HashSet<TabId>,
    pub github_connected: bool,
    pub github_error: Option<String>,
    pub prs: Vec<crate::github::Pr>,
}

/// A hidden page loaded under a reserved tab id while the user types, so
/// pressing Enter shows it already loaded.
#[derive(Debug, Clone)]
pub struct Prerender {
    pub tab: TabId,
    pub url: String,
    pub finished: bool,
    /// The Profile it was created for; a different Space may need another.
    pub profile: String,
}

/// How long a page took to load, for the toolbar readout and benchmarks.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Default)]
pub struct LoadTiming {
    pub tab: u64,
    /// From the click (or load start) to the page's load event, as seen by Ara.
    pub total_ms: u64,
    pub ttfb_ms: u64,
    pub dcl_ms: u64,
    pub load_ms: u64,
    /// From the click until the page first painted — what the user perceives.
    pub paint_ms: u64,
    /// The page was pre-loaded; it was on screen the moment Enter was pressed.
    pub instant: bool,
}

pub type Shared = Mutex<App>;

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl App {
    pub fn new(ws: Workspace, store: Option<Store>, shield: Shield, rules: Vec<Rule>) -> App {
        let router = Router::new(rules.clone()).unwrap_or_default();
        App {
            ws,
            store,
            shield,
            rules,
            router,
            viewport: Rect::default(),
            window: Rect::default(),
            live: HashSet::new(),
            pinned_hosts: HashMap::new(),
            overlay: Overlay::None,
            focus_mode: false,
            dirty: false,
            last_payload: String::new(),
            little_seq: 0,
            guard: Default::default(),
            favicons: HashMap::new(),
            nav_start: HashMap::new(),
            loads: HashMap::new(),
            thumbs_dir: None,
            chrome_ready_ms: None,
            prerender: None,
            warm: HashSet::new(),
            github_connected: false,
            github_error: None,
            prs: Vec::new(),
        }
    }

    /// Stamps the kernel clock; call before any kernel operation.
    pub fn tick(&mut self) -> &mut Workspace {
        self.ws.set_now(now_ms());
        self.dirty = true;
        &mut self.ws
    }

    pub fn active_url(&self) -> Option<String> {
        self.ws
            .active_tab()
            .and_then(|t| self.ws.tab(t))
            .map(|t| t.url.clone())
    }

    pub fn active_host(&self) -> Option<String> {
        let u = url::Url::parse(&self.active_url()?).ok()?;
        u.host_str()
            .map(|h| h.trim_start_matches("www.").to_string())
    }

    pub fn persist(&mut self) {
        if !self.dirty {
            return;
        }
        if let Some(store) = &self.store {
            let _ = store.save_workspace(&self.ws);
            let _ = store.put(
                "shield.relaxed",
                &self.shield.relaxed_hosts().cloned().collect::<Vec<_>>(),
            );
            let _ = store.put("shield.zaps", self.shield.all_zaps());
            let _ = store.put("rules", &self.rules);
            let _ = store.put("favicons", &self.favicons);
        }
        self.dirty = false;
    }
}
