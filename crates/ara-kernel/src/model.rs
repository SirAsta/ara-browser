use serde::{Deserialize, Serialize};

macro_rules! id_type {
    ($($name:ident),*) => {$(
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub u64);
    )*};
}
id_type!(ProfileId, SpaceId, TabId, FolderId, SplitId);

/// An identity: cookies, storage, logins. Spaces bind to exactly one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub id: ProfileId,
    pub name: String,
    /// Stable key the engine uses to pick an isolated website data store.
    pub data_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PinnedNode {
    Tab(TabId),
    Folder {
        id: FolderId,
        name: String,
        collapsed: bool,
        children: Vec<PinnedNode>,
    },
}

/// A named workspace with its own Favorites, Pinned tree and Today list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Space {
    pub id: SpaceId,
    pub name: String,
    pub icon: String,
    pub accent: String,
    pub profile: ProfileId,
    pub favorites: Vec<TabId>,
    pub pinned: Vec<PinnedNode>,
    /// Newest first.
    pub today: Vec<TabId>,
    pub active: Option<TabId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TabState {
    Live,
    Sleeping,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tab {
    pub id: TabId,
    pub space: SpaceId,
    pub url: String,
    pub title: String,
    pub custom_title: Option<String>,
    /// Set for Favorites and Pinned tabs: where "reset" and "close" return to.
    pub home_url: Option<String>,
    pub favicon: Option<String>,
    pub last_active_ms: u64,
    pub state: TabState,
    pub audible: bool,
}

/// The URL of Ara's built-in New Tab page. It is drawn by the chrome, not a webview.
pub const NEW_TAB_URL: &str = "ara://newtab";
/// Ara's Settings page, also drawn by the chrome.
pub const SETTINGS_URL: &str = "ara://settings";

impl Tab {
    pub fn is_new_tab(&self) -> bool {
        self.url == NEW_TAB_URL
    }

    /// Pages Ara draws itself: no webview, never archived or slept.
    pub fn is_internal(&self) -> bool {
        self.url.starts_with("ara://")
    }

    /// The user's rename if any, else the page title, else the URL.
    pub fn display_title(&self) -> &str {
        if self.is_new_tab() {
            return "New Tab";
        }
        if self.url == SETTINGS_URL {
            return "Settings";
        }
        if let Some(t) = self.custom_title.as_deref().filter(|t| !t.is_empty()) {
            return t;
        }
        if !self.title.is_empty() {
            return &self.title;
        }
        &self.url
    }
}

/// Page-reported changes to a tab.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabUpdate {
    pub url: Option<String>,
    pub title: Option<String>,
    pub favicon: Option<String>,
    pub audible: Option<bool>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Zone {
    Favorites,
    Pinned(Option<FolderId>),
    Today,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeRef {
    Tab(TabId),
    Folder(FolderId),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Archived {
    pub tab: Tab,
    pub archived_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Split {
    pub id: SplitId,
    pub panes: Vec<TabId>,
}

pub const MAX_SPLIT_PANES: usize = 4;
pub const MAX_ARCHIVE: usize = 1000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Placement {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    System,
    Light,
    Dark,
}

/// The first Space's color: a soft sky blue.
pub const DEFAULT_ACCENT: &str = "#5B8DEF";

/// Google, the engine most people expect. Users can pick another.
pub const DEFAULT_SEARCH: &str = "https://www.google.com/search?q={q}";
/// v0's original default, migrated to [`DEFAULT_SEARCH`] on load.
const OLD_DEFAULT_SEARCH: &str = "https://duckduckgo.com/?q={q}";

impl Settings {
    /// Moves settings saved by older versions onto current defaults.
    pub fn migrate(&mut self) {
        if self.search_template == OLD_DEFAULT_SEARCH {
            self.search_template = DEFAULT_SEARCH.into();
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub placement: Placement,
    pub autohide: bool,
    pub compact: bool,
    pub theme: Theme,
    pub archive_after_ms: u64,
    pub sleep_after_ms: u64,
    pub search_template: String,
    pub reduce_motion: bool,
    /// Load the top Command Bar result while the user types.
    pub preload: bool,
    /// Master switch for every AI surface. Off until the user turns it on.
    pub ai_enabled: bool,
    pub ai_provider: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            placement: Placement::Left,
            autohide: false,
            compact: false,
            theme: Theme::System,
            archive_after_ms: 12 * 60 * 60 * 1000,
            sleep_after_ms: 10 * 60 * 1000,
            search_template: DEFAULT_SEARCH.into(),
            reduce_motion: false,
            preload: true,
            ai_enabled: false,
            ai_provider: "anthropic".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum KernelError {
    #[error("not found")]
    NotFound,
    #[error("a split holds at most {MAX_SPLIT_PANES} panes")]
    SplitFull,
    #[error("invalid move")]
    InvalidMove,
    #[error("the last space cannot be removed")]
    LastSpace,
}
