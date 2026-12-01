//! Shell state shared between commands, menu actions and page callbacks.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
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
        }
        self.dirty = false;
    }
}
