use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::model::*;
use crate::tree;

/// All browser state that is not page content. Pure data plus operations;
/// the shell maps it onto webviews.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Workspace {
    pub profiles: Vec<Profile>,
    pub spaces: Vec<Space>,
    pub tabs: BTreeMap<TabId, Tab>,
    /// Newest first.
    pub archive: Vec<Archived>,
    pub active_space: SpaceId,
    pub splits: Vec<Split>,
    pub settings: Settings,
    next_id: u64,
    #[serde(skip)]
    now_ms: u64,
}

impl Default for Workspace {
    fn default() -> Self {
        Workspace::new_default()
    }
}

/// Space colors, cool and calm first. The first is the default.
const SPACE_ACCENTS: &[&str] = &[
    DEFAULT_ACCENT,
    "#8B7CF6",
    "#3FB28C",
    "#E879A9",
    "#56B6C2",
    "#7C83DB",
];

impl Workspace {
    pub fn new_default() -> Workspace {
        let mut w = Workspace {
            profiles: vec![],
            spaces: vec![],
            tabs: BTreeMap::new(),
            archive: vec![],
            active_space: SpaceId(0),
            splits: vec![],
            settings: Settings::default(),
            next_id: 1,
            now_ms: 0,
        };
        let p = w.add_profile("Personal");
        let s = w.add_space("Personal", p);
        w.active_space = s;
        w
    }

    /// Sets the clock used to stamp activity. The shell calls this before each operation.
    pub fn set_now(&mut self, now_ms: u64) {
        self.now_ms = now_ms;
    }

    pub fn now(&self) -> u64 {
        self.now_ms
    }

    fn next(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Restores invariants after loading saved state: the id counter is past
    /// every id in use, there is at least one Space, and no list or active
    /// pointer refers to a tab that no longer exists.
    pub fn repair(&mut self) {
        self.settings.migrate();
        for s in &mut self.spaces {
            // v0 defaulted to amber; users found it too orange.
            if s.accent.eq_ignore_ascii_case("#E8B04B") {
                s.accent = DEFAULT_ACCENT.into();
            }
        }
        let mut max = 0u64;
        for p in &self.profiles {
            max = max.max(p.id.0);
        }
        for s in &self.spaces {
            max = max.max(s.id.0);
            let mut folders = vec![];
            collect_folder_ids(&s.pinned, &mut folders);
            max = folders.into_iter().fold(max, u64::max);
        }
        for t in self.tabs.keys() {
            max = max.max(t.0);
        }
        for sp in &self.splits {
            max = max.max(sp.id.0);
        }
        self.next_id = self.next_id.max(max + 1);

        if self.profiles.is_empty() {
            self.add_profile("Personal");
        }
        if self.spaces.is_empty() {
            let p = self.profiles[0].id;
            let s = self.add_space("Personal", p);
            self.active_space = s;
        }
        let first_profile = self.profiles[0].id;
        let profiles: Vec<ProfileId> = self.profiles.iter().map(|p| p.id).collect();
        let tabs: std::collections::BTreeSet<TabId> = self.tabs.keys().copied().collect();
        for s in &mut self.spaces {
            if !profiles.contains(&s.profile) {
                s.profile = first_profile;
            }
            s.today.retain(|t| tabs.contains(t));
            s.favorites.retain(|t| tabs.contains(t));
            prune_tree(&mut s.pinned, &tabs);
            if s.active.is_some_and(|a| !tabs.contains(&a)) {
                s.active = None;
            }
        }
        if self.space(self.active_space).is_none() {
            self.active_space = self.spaces[0].id;
        }
        for sp in &mut self.splits {
            sp.panes.retain(|t| tabs.contains(t));
        }
        self.splits.retain(|s| s.panes.len() >= 2);
    }

    // ----- lookups -------------------------------------------------------

    pub fn space(&self, id: SpaceId) -> Option<&Space> {
        self.spaces.iter().find(|s| s.id == id)
    }

    fn space_mut(&mut self, id: SpaceId) -> Option<&mut Space> {
        self.spaces.iter_mut().find(|s| s.id == id)
    }

    pub fn profile(&self, id: ProfileId) -> Option<&Profile> {
        self.profiles.iter().find(|p| p.id == id)
    }

    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.get(&id)
    }

    /// The Profile a tab's webview must use.
    pub fn profile_of_tab(&self, id: TabId) -> Option<&Profile> {
        let space = self.space(self.tab(id)?.space)?;
        self.profile(space.profile)
    }

    pub fn active_tab(&self) -> Option<TabId> {
        self.space(self.active_space).and_then(|s| s.active)
    }

    pub fn zone_of(&self, id: TabId) -> Option<Zone> {
        let s = self.space(self.tab(id)?.space)?;
        if s.favorites.contains(&id) {
            Some(Zone::Favorites)
        } else if s.today.contains(&id) {
            Some(Zone::Today)
        } else {
            tree::parent_of_tab(&s.pinned, id).map(Zone::Pinned)
        }
    }

    pub fn split_of(&self, id: TabId) -> Option<&Split> {
        self.splits.iter().find(|s| s.panes.contains(&id))
    }

    // ----- profiles & spaces --------------------------------------------

    pub fn add_profile(&mut self, name: &str) -> ProfileId {
        let id = ProfileId(self.next());
        self.profiles.push(Profile {
            id,
            name: name.into(),
            data_key: format!("ara-profile-{}", id.0),
        });
        id
    }

    pub fn add_space(&mut self, name: &str, profile: ProfileId) -> SpaceId {
        let id = SpaceId(self.next());
        let accent = SPACE_ACCENTS[self.spaces.len() % SPACE_ACCENTS.len()].to_string();
        self.spaces.push(Space {
            id,
            name: name.into(),
            icon: String::new(),
            accent,
            profile,
            favorites: vec![],
            pinned: vec![],
            today: vec![],
            active: None,
        });
        id
    }

    pub fn update_space(
        &mut self,
        id: SpaceId,
        name: Option<String>,
        icon: Option<String>,
        accent: Option<String>,
    ) {
        if let Some(s) = self.space_mut(id) {
            if let Some(n) = name {
                s.name = n;
            }
            if let Some(i) = icon {
                s.icon = i;
            }
            if let Some(a) = accent {
                s.accent = a;
            }
        }
    }

    pub fn remove_space(&mut self, id: SpaceId) -> Result<(), KernelError> {
        if self.spaces.len() <= 1 {
            return Err(KernelError::LastSpace);
        }
        let idx = self
            .spaces
            .iter()
            .position(|s| s.id == id)
            .ok_or(KernelError::NotFound)?;
        let ids: Vec<TabId> = self
            .tabs
            .values()
            .filter(|t| t.space == id)
            .map(|t| t.id)
            .collect();
        for t in ids {
            self.unsplit_pane(t);
            if let Some(tab) = self.tabs.remove(&t) {
                self.push_archive(tab);
            }
        }
        self.spaces.remove(idx);
        if self.active_space == id {
            self.active_space = self.spaces[idx.min(self.spaces.len() - 1)].id;
        }
        Ok(())
    }

    pub fn switch_space(&mut self, id: SpaceId) {
        if self.space(id).is_some() {
            self.active_space = id;
            if let Some(t) = self.active_tab() {
                self.touch(t);
            }
        }
    }

    // ----- tabs ----------------------------------------------------------

    /// Opens a tab in the active Space.
    pub fn open_tab(&mut self, url: &str, zone: Zone, activate: bool) -> TabId {
        self.open_tab_in(self.active_space, url, zone, activate)
    }

    /// Reserves a tab id ahead of time, so a page can be pre-loaded under the
    /// id its tab will have once the user commits to it.
    pub fn reserve_tab_id(&mut self) -> TabId {
        TabId(self.next())
    }

    /// Opens a Today tab under a reserved id and activates it. If the active
    /// tab is a New Tab page, the new tab takes its place.
    pub fn open_reserved(&mut self, id: TabId, url: &str) -> TabId {
        let space = self.active_space;
        let ntp = self
            .active_tab()
            .filter(|t| self.tab(*t).is_some_and(Tab::is_new_tab));
        let index = ntp.and_then(|n| self.space(space)?.today.iter().position(|t| *t == n));
        if let Some(n) = ntp {
            self.detach_tab(n);
            self.tabs.remove(&n);
        }
        self.tabs.insert(
            id,
            Tab {
                id,
                space,
                url: url.into(),
                title: String::new(),
                custom_title: None,
                home_url: None,
                favicon: None,
                last_active_ms: self.now_ms,
                state: TabState::Live,
                audible: false,
            },
        );
        self.insert_into_zone(space, id, Zone::Today, index.unwrap_or(usize::MAX));
        self.activate(id);
        id
    }

    /// Opens the Settings page, or focuses it if it's already open.
    pub fn open_settings(&mut self) -> TabId {
        let existing = self
            .tabs
            .values()
            .find(|t| t.url == SETTINGS_URL)
            .map(|t| t.id);
        match existing {
            Some(t) => {
                self.activate(t);
                t
            }
            None => self.open_tab_in(self.active_space, SETTINGS_URL, Zone::Today, true),
        }
    }

    /// Opens (or re-focuses an untouched) New Tab page in the active Space.
    pub fn open_new_tab(&mut self) -> TabId {
        let space = self.active_space;
        let existing = self.space(space).and_then(|s| {
            s.today
                .iter()
                .copied()
                .find(|t| self.tab(*t).is_some_and(Tab::is_new_tab))
        });
        match existing {
            Some(t) => {
                self.activate(t);
                t
            }
            None => self.open_tab_in(space, NEW_TAB_URL, Zone::Today, true),
        }
    }

    pub fn open_tab_in(&mut self, space: SpaceId, url: &str, zone: Zone, activate: bool) -> TabId {
        let space = if self.space(space).is_some() {
            space
        } else {
            self.active_space
        };
        let id = TabId(self.next());
        let pinned = !matches!(zone, Zone::Today);
        self.tabs.insert(
            id,
            Tab {
                id,
                space,
                url: url.into(),
                title: String::new(),
                custom_title: None,
                home_url: pinned.then(|| url.to_string()),
                favicon: None,
                last_active_ms: self.now_ms,
                state: TabState::Live,
                audible: false,
            },
        );
        self.insert_into_zone(space, id, zone, usize::MAX);
        if activate {
            self.activate(id);
        }
        id
    }

    fn insert_into_zone(&mut self, space: SpaceId, id: TabId, zone: Zone, index: usize) {
        let Some(s) = self.space_mut(space) else {
            return;
        };
        match zone {
            Zone::Today => {
                // New Today tabs land on top unless an explicit position is given.
                let i = if index == usize::MAX {
                    0
                } else {
                    index.min(s.today.len())
                };
                s.today.insert(i, id);
            }
            Zone::Favorites => {
                let i = index.min(s.favorites.len());
                s.favorites.insert(i, id);
            }
            Zone::Pinned(folder) => {
                let list = match tree::children_mut(&mut s.pinned, folder) {
                    Some(l) => l,
                    None => &mut s.pinned,
                };
                let i = index.min(list.len());
                list.insert(i, PinnedNode::Tab(id));
            }
        }
    }

    /// Removes a tab from whichever sidebar list holds it.
    fn detach_tab(&mut self, id: TabId) {
        let Some(space) = self.tab(id).map(|t| t.space) else {
            return;
        };
        if let Some(s) = self.space_mut(space) {
            s.today.retain(|t| *t != id);
            s.favorites.retain(|t| *t != id);
            tree::remove_where(&mut s.pinned, &tree::is_tab(id));
        }
    }

    pub fn activate(&mut self, id: TabId) {
        let Some(space) = self.tab(id).map(|t| t.space) else {
            return;
        };
        self.active_space = space;
        if let Some(s) = self.space_mut(space) {
            s.active = Some(id);
        }
        self.touch(id);
    }

    fn touch(&mut self, id: TabId) {
        let now = self.now_ms;
        if let Some(t) = self.tabs.get_mut(&id) {
            t.last_active_ms = now;
            t.state = TabState::Live;
        }
    }

    pub fn update_tab(&mut self, id: TabId, u: TabUpdate) {
        if let Some(t) = self.tabs.get_mut(&id) {
            if let Some(url) = u.url {
                t.url = url;
            }
            if let Some(title) = u.title {
                t.title = title;
            }
            if let Some(f) = u.favicon {
                t.favicon = Some(f).filter(|f| !f.is_empty());
            }
            if let Some(a) = u.audible {
                t.audible = a;
            }
        }
    }

    pub fn mark_sleeping(&mut self, id: TabId) {
        if let Some(t) = self.tabs.get_mut(&id) {
            t.state = TabState::Sleeping;
        }
    }

    pub fn rename_tab(&mut self, id: TabId, name: Option<String>) {
        if let Some(t) = self.tabs.get_mut(&id) {
            t.custom_title = name.filter(|n| !n.trim().is_empty());
        }
    }

    /// Sends a Favorite or Pinned tab back to its home URL. Returns the URL to load.
    pub fn reset_to_home(&mut self, id: TabId) -> Option<String> {
        let t = self.tabs.get_mut(&id)?;
        let home = t.home_url.clone()?;
        t.url = home.clone();
        Some(home)
    }

    /// Opens `url` as if clicked from `source`. Links from Favorites and
    /// Pinned tabs open a new Today tab so the pinned tab keeps its place.
    pub fn open_from(&mut self, source: TabId, url: &str) -> TabId {
        match self.zone_of(source) {
            Some(Zone::Today) => {
                self.update_tab(
                    source,
                    TabUpdate {
                        url: Some(url.into()),
                        ..Default::default()
                    },
                );
                source
            }
            Some(_) => {
                let space = self
                    .tab(source)
                    .map(|t| t.space)
                    .unwrap_or(self.active_space);
                self.open_tab_in(space, url, Zone::Today, true)
            }
            None => self.open_tab(url, Zone::Today, true),
        }
    }

    /// The sibling list a tab lives in, for picking a neighbour on close.
    fn sibling_tabs(&self, id: TabId) -> Vec<TabId> {
        let Some(s) = self.tab(id).and_then(|t| self.space(t.space)) else {
            return vec![];
        };
        match self.zone_of(id) {
            Some(Zone::Today) => s.today.clone(),
            Some(Zone::Favorites) => s.favorites.clone(),
            Some(Zone::Pinned(folder)) => {
                let mut pinned = s.pinned.clone();
                tree::children_mut(&mut pinned, folder)
                    .map(|c| {
                        c.iter()
                            .filter_map(|n| match n {
                                PinnedNode::Tab(t) => Some(*t),
                                _ => None,
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            }
            None => vec![],
        }
    }

    fn neighbour(&self, id: TabId) -> Option<TabId> {
        let list = self.sibling_tabs(id);
        let idx = list.iter().position(|t| *t == id)?;
        let rest: Vec<TabId> = list.into_iter().filter(|t| *t != id).collect();
        rest.get(idx)
            .or_else(|| idx.checked_sub(1).and_then(|i| rest.get(i)))
            .copied()
    }

    /// Closes a tab. Today tabs go to the Archive; Favorites and Pinned tabs
    /// unload and return to their home URL but keep their place.
    pub fn close_tab(&mut self, id: TabId) {
        let Some(tab) = self.tab(id).cloned() else {
            return;
        };
        let was_active = self.space(tab.space).and_then(|s| s.active) == Some(id);
        let next = if was_active { self.neighbour(id) } else { None };
        self.unsplit_pane(id);
        match self.zone_of(id) {
            Some(Zone::Today) | None => {
                self.detach_tab(id);
                if let Some(t) = self.tabs.remove(&id) {
                    self.push_archive(t);
                }
            }
            Some(_) => {
                if let Some(t) = self.tabs.get_mut(&id) {
                    t.state = TabState::Sleeping;
                    if let Some(home) = t.home_url.clone() {
                        t.url = home;
                    }
                }
            }
        }
        if was_active {
            if let Some(s) = self.space_mut(tab.space) {
                s.active = next;
            }
            if let Some(n) = next {
                self.touch(n);
            }
        }
    }

    fn push_archive(&mut self, mut tab: Tab) {
        if tab.is_internal() {
            return;
        }
        tab.state = TabState::Sleeping;
        tab.audible = false;
        self.archive.insert(
            0,
            Archived {
                tab,
                archived_ms: self.now_ms,
            },
        );
        self.archive.truncate(MAX_ARCHIVE);
    }

    pub fn restore_archived(&mut self, index: usize) -> Option<TabId> {
        if index >= self.archive.len() {
            return None;
        }
        let a = self.archive.remove(index);
        let space = if self.space(a.tab.space).is_some() {
            a.tab.space
        } else {
            self.active_space
        };
        let id = self.open_tab_in(space, &a.tab.url, Zone::Today, true);
        if let Some(t) = self.tabs.get_mut(&id) {
            t.title = a.tab.title;
            t.favicon = a.tab.favicon;
        }
        Some(id)
    }

    pub fn clear_today(&mut self, space: SpaceId) {
        let Some(today) = self.space(space).map(|s| s.today.clone()) else {
            return;
        };
        let active = self.space(space).and_then(|s| s.active);
        for id in today {
            self.unsplit_pane(id);
            self.detach_tab(id);
            if let Some(t) = self.tabs.remove(&id) {
                self.push_archive(t);
            }
        }
        let gone = active.is_some_and(|a| !self.tabs.contains_key(&a));
        if gone {
            if let Some(s) = self.space_mut(space) {
                s.active = None;
            }
        }
    }

    pub fn move_tab_to_space(&mut self, id: TabId, space: SpaceId) {
        if self.space(space).is_none() || self.tab(id).is_none() {
            return;
        }
        let old = self.tab(id).map(|t| t.space).unwrap();
        if old == space {
            return;
        }
        let was_active = self.space(old).and_then(|s| s.active) == Some(id);
        let next = if was_active { self.neighbour(id) } else { None };
        self.unsplit_pane(id);
        self.detach_tab(id);
        let profile_changes =
            self.space(old).map(|s| s.profile) != self.space(space).map(|s| s.profile);
        if let Some(t) = self.tabs.get_mut(&id) {
            t.space = space;
            t.home_url = None;
            // A webview is bound to its Profile's data store; a new Profile needs a fresh one.
            if profile_changes {
                t.state = TabState::Sleeping;
            }
        }
        if was_active {
            if let Some(s) = self.space_mut(old) {
                s.active = next;
            }
        }
        self.insert_into_zone(space, id, Zone::Today, usize::MAX);
    }

    // ----- pinning & folders --------------------------------------------

    pub fn pin(&mut self, id: TabId, folder: Option<FolderId>) -> Result<(), KernelError> {
        self.move_node(NodeRef::Tab(id), Zone::Pinned(folder), usize::MAX)
    }

    pub fn add_favorite(&mut self, id: TabId) -> Result<(), KernelError> {
        self.move_node(NodeRef::Tab(id), Zone::Favorites, usize::MAX)
    }

    pub fn unpin(&mut self, id: TabId) -> Result<(), KernelError> {
        self.move_node(NodeRef::Tab(id), Zone::Today, 0)
    }

    pub fn create_folder(
        &mut self,
        space: SpaceId,
        parent: Option<FolderId>,
        name: &str,
    ) -> FolderId {
        let id = FolderId(self.next());
        if let Some(s) = self.space_mut(space) {
            let node = PinnedNode::Folder {
                id,
                name: name.into(),
                collapsed: false,
                children: vec![],
            };
            match tree::children_mut(&mut s.pinned, parent) {
                Some(list) => list.push(node),
                None => s.pinned.push(node),
            }
        }
        id
    }

    fn space_of_folder(&self, fid: FolderId) -> Option<SpaceId> {
        self.spaces
            .iter()
            .find(|s| tree::contains_folder(&s.pinned, fid))
            .map(|s| s.id)
    }

    pub fn rename_folder(&mut self, fid: FolderId, new_name: &str) {
        for s in &mut self.spaces {
            if let Some(PinnedNode::Folder { name, .. }) = tree::find_folder_mut(&mut s.pinned, fid)
            {
                *name = new_name.into();
            }
        }
    }

    pub fn set_folder_collapsed(&mut self, fid: FolderId, value: bool) {
        for s in &mut self.spaces {
            if let Some(PinnedNode::Folder { collapsed, .. }) =
                tree::find_folder_mut(&mut s.pinned, fid)
            {
                *collapsed = value;
            }
        }
    }

    /// Deletes a folder, keeping its contents where the folder was.
    pub fn delete_folder(&mut self, fid: FolderId) {
        for s in &mut self.spaces {
            if tree::dissolve_folder(&mut s.pinned, fid) {
                return;
            }
        }
    }

    /// Moves a tab or folder to `dest` at `index` (clamped). Tabs entering
    /// Favorites/Pinned get a home URL; tabs entering Today lose it.
    pub fn move_node(
        &mut self,
        node: NodeRef,
        dest: Zone,
        index: usize,
    ) -> Result<(), KernelError> {
        match node {
            NodeRef::Tab(id) => {
                let space = self.tab(id).ok_or(KernelError::NotFound)?.space;
                if let Zone::Pinned(Some(f)) = dest {
                    if self.space_of_folder(f) != Some(space) {
                        return Err(KernelError::InvalidMove);
                    }
                }
                self.detach_tab(id);
                if let Some(t) = self.tabs.get_mut(&id) {
                    match dest {
                        Zone::Today => t.home_url = None,
                        _ => {
                            if t.home_url.is_none() {
                                t.home_url = Some(t.url.clone());
                            }
                        }
                    }
                }
                let index = if index == usize::MAX && dest == Zone::Today {
                    0
                } else {
                    index
                };
                self.insert_into_zone(space, id, dest, index);
                Ok(())
            }
            NodeRef::Folder(fid) => {
                let Zone::Pinned(parent) = dest else {
                    return Err(KernelError::InvalidMove);
                };
                let space = self.space_of_folder(fid).ok_or(KernelError::NotFound)?;
                let s = self.space_mut(space).ok_or(KernelError::NotFound)?;
                if let Some(p) = parent {
                    let mut probe = s.pinned.clone();
                    let inside = match tree::find_folder_mut(&mut probe, fid) {
                        Some(PinnedNode::Folder { id, children, .. }) => {
                            *id == p || tree::contains_folder(children, p)
                        }
                        _ => false,
                    };
                    if inside || !tree::contains_folder(&s.pinned, p) {
                        return Err(KernelError::InvalidMove);
                    }
                }
                let folder = tree::remove_where(&mut s.pinned, &tree::is_folder(fid))
                    .ok_or(KernelError::NotFound)?;
                let list =
                    tree::children_mut(&mut s.pinned, parent).ok_or(KernelError::NotFound)?;
                let i = index.min(list.len());
                list.insert(i, folder);
                Ok(())
            }
        }
    }

    // ----- split view ----------------------------------------------------

    /// Puts `b` in a split with `a`, joining `a`'s split if it has one.
    pub fn split(&mut self, a: TabId, b: TabId) -> Result<SplitId, KernelError> {
        if a == b || self.tab(a).is_none() || self.tab(b).is_none() {
            return Err(KernelError::InvalidMove);
        }
        if let Some(s) = self.split_of(a) {
            let sid = s.id;
            if s.panes.contains(&b) {
                return Ok(sid);
            }
            if s.panes.len() >= MAX_SPLIT_PANES {
                return Err(KernelError::SplitFull);
            }
            self.unsplit_pane(b);
            let s = self
                .splits
                .iter_mut()
                .find(|s| s.id == sid)
                .ok_or(KernelError::NotFound)?;
            s.panes.push(b);
            return Ok(sid);
        }
        if self.split_of(b).is_some() {
            return self.split(b, a);
        }
        let id = SplitId(self.next());
        self.splits.push(Split {
            id,
            panes: vec![a, b],
        });
        Ok(id)
    }

    /// Takes a tab out of its split; a split left with one pane dissolves.
    pub fn unsplit_pane(&mut self, id: TabId) {
        for s in &mut self.splits {
            s.panes.retain(|t| *t != id);
        }
        self.splits.retain(|s| s.panes.len() >= 2);
    }

    // ----- lifecycle -----------------------------------------------------

    fn visible_tabs(&self) -> Vec<TabId> {
        match self.active_tab() {
            Some(a) => match self.split_of(a) {
                Some(s) => s.panes.clone(),
                None => vec![a],
            },
            None => vec![],
        }
    }

    /// Archives Today tabs untouched for longer than `archive_after_ms`.
    pub fn archive_sweep(&mut self) -> Vec<TabId> {
        let now = self.now_ms;
        let limit = self.settings.archive_after_ms;
        let stale: Vec<TabId> = self
            .spaces
            .iter()
            .flat_map(|s| {
                s.today
                    .iter()
                    .copied()
                    .filter(move |t| s.active != Some(*t))
            })
            .filter(|id| {
                self.tab(*id)
                    .is_some_and(|t| !t.audible && now.saturating_sub(t.last_active_ms) >= limit)
                    && self.split_of(*id).is_none()
            })
            .collect();
        for id in &stale {
            self.detach_tab(*id);
            if let Some(t) = self.tabs.remove(id) {
                if !t.is_internal() {
                    self.push_archive(t);
                }
            }
        }
        stale
    }

    /// Live Today tabs that may be discarded to save memory.
    pub fn sleep_candidates(&self) -> Vec<TabId> {
        let now = self.now_ms;
        let visible = self.visible_tabs();
        self.tabs
            .values()
            .filter(|t| {
                t.state == TabState::Live
                    && !t.audible
                    && !t.is_internal()
                    && !visible.contains(&t.id)
            })
            .filter(|t| now.saturating_sub(t.last_active_ms) >= self.settings.sleep_after_ms)
            .filter(|t| self.zone_of(t.id) == Some(Zone::Today))
            .map(|t| t.id)
            .collect()
    }

    /// Tabs that should currently have a webview on screen.
    pub fn on_screen(&self) -> Vec<TabId> {
        self.visible_tabs()
    }
}

fn collect_folder_ids(nodes: &[PinnedNode], out: &mut Vec<u64>) {
    for n in nodes {
        if let PinnedNode::Folder { id, children, .. } = n {
            out.push(id.0);
            collect_folder_ids(children, out);
        }
    }
}

fn prune_tree(nodes: &mut Vec<PinnedNode>, tabs: &std::collections::BTreeSet<TabId>) {
    nodes.retain(|n| !matches!(n, PinnedNode::Tab(t) if !tabs.contains(t)));
    for n in nodes.iter_mut() {
        if let PinnedNode::Folder { children, .. } = n {
            prune_tree(children, tabs);
        }
    }
}
