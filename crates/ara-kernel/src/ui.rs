//! A serializable view of the workspace for the chrome UI.

use serde::Serialize;

use crate::model::*;
use crate::workspace::Workspace;

#[derive(Debug, Clone, Serialize)]
pub struct UiTab {
    pub id: TabId,
    pub url: String,
    pub title: String,
    pub renamed: bool,
    pub favicon: Option<String>,
    pub sleeping: bool,
    pub audible: bool,
    pub home_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum UiNode {
    Tab(UiTab),
    Folder {
        id: FolderId,
        name: String,
        collapsed: bool,
        children: Vec<UiNode>,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct UiSpace {
    pub id: SpaceId,
    pub name: String,
    pub icon: String,
    pub accent: String,
    pub profile: ProfileId,
    pub favorites: Vec<UiTab>,
    pub pinned: Vec<UiNode>,
    pub today: Vec<UiTab>,
    pub active: Option<TabId>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UiArchived {
    pub index: usize,
    pub title: String,
    pub url: String,
    pub favicon: Option<String>,
    pub archived_ms: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct UiProfile {
    pub id: ProfileId,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct UiState {
    pub profiles: Vec<UiProfile>,
    pub spaces: Vec<UiSpace>,
    pub active_space: SpaceId,
    pub active_tab: Option<TabId>,
    pub visible: Vec<TabId>,
    pub archive: Vec<UiArchived>,
    pub settings: Settings,
}

impl Workspace {
    fn ui_tab(&self, id: TabId) -> Option<UiTab> {
        let t = self.tab(id)?;
        Some(UiTab {
            id,
            url: t.url.clone(),
            title: t.display_title().to_string(),
            renamed: t.custom_title.is_some(),
            favicon: t.favicon.clone(),
            sleeping: t.state == TabState::Sleeping,
            audible: t.audible,
            home_url: t.home_url.clone(),
        })
    }

    fn ui_nodes(&self, nodes: &[PinnedNode]) -> Vec<UiNode> {
        nodes
            .iter()
            .filter_map(|n| match n {
                PinnedNode::Tab(t) => self.ui_tab(*t).map(UiNode::Tab),
                PinnedNode::Folder {
                    id,
                    name,
                    collapsed,
                    children,
                } => Some(UiNode::Folder {
                    id: *id,
                    name: name.clone(),
                    collapsed: *collapsed,
                    children: self.ui_nodes(children),
                }),
            })
            .collect()
    }

    /// Everything the chrome UI needs to render, in one value.
    pub fn snapshot(&self) -> UiState {
        UiState {
            profiles: self
                .profiles
                .iter()
                .map(|p| UiProfile {
                    id: p.id,
                    name: p.name.clone(),
                })
                .collect(),
            spaces: self
                .spaces
                .iter()
                .map(|s| UiSpace {
                    id: s.id,
                    name: s.name.clone(),
                    icon: s.icon.clone(),
                    accent: s.accent.clone(),
                    profile: s.profile,
                    favorites: s.favorites.iter().filter_map(|t| self.ui_tab(*t)).collect(),
                    pinned: self.ui_nodes(&s.pinned),
                    today: s.today.iter().filter_map(|t| self.ui_tab(*t)).collect(),
                    active: s.active,
                })
                .collect(),
            active_space: self.active_space,
            active_tab: self.active_tab(),
            visible: self.on_screen(),
            archive: self
                .archive
                .iter()
                .take(200)
                .enumerate()
                .map(|(index, a)| UiArchived {
                    index,
                    title: a.tab.display_title().to_string(),
                    url: a.tab.url.clone(),
                    favicon: a.tab.favicon.clone(),
                    archived_ms: a.archived_ms,
                })
                .collect(),
            settings: self.settings.clone(),
        }
    }
}
