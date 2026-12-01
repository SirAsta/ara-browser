//! Helpers for the Pinned folder tree.

use crate::model::{FolderId, PinnedNode, TabId};

/// The child list of `folder`, or the root when `folder` is `None`.
pub fn children_mut(
    root: &mut Vec<PinnedNode>,
    folder: Option<FolderId>,
) -> Option<&mut Vec<PinnedNode>> {
    let Some(fid) = folder else {
        return Some(root);
    };
    for node in root.iter_mut() {
        if let PinnedNode::Folder { id, children, .. } = node {
            if *id == fid {
                return Some(children);
            }
            if let Some(found) = children_mut(children, folder) {
                return Some(found);
            }
        }
    }
    None
}

pub fn find_folder_mut(nodes: &mut [PinnedNode], fid: FolderId) -> Option<&mut PinnedNode> {
    for node in nodes.iter_mut() {
        if let PinnedNode::Folder { id, .. } = node {
            if *id == fid {
                return Some(node);
            }
        }
        if let PinnedNode::Folder { children, .. } = node {
            if let Some(found) = find_folder_mut(children, fid) {
                return Some(found);
            }
        }
    }
    None
}

/// The folder containing `tab` (`Some(None)` = root), if the tab is in the tree.
pub fn parent_of_tab(nodes: &[PinnedNode], tab: TabId) -> Option<Option<FolderId>> {
    fn walk(
        nodes: &[PinnedNode],
        tab: TabId,
        parent: Option<FolderId>,
    ) -> Option<Option<FolderId>> {
        for node in nodes {
            match node {
                PinnedNode::Tab(t) if *t == tab => return Some(parent),
                PinnedNode::Folder { id, children, .. } => {
                    if let Some(p) = walk(children, tab, Some(*id)) {
                        return Some(p);
                    }
                }
                _ => {}
            }
        }
        None
    }
    walk(nodes, tab, None)
}

pub fn contains_folder(nodes: &[PinnedNode], fid: FolderId) -> bool {
    nodes.iter().any(|n| match n {
        PinnedNode::Folder { id, children, .. } => *id == fid || contains_folder(children, fid),
        _ => false,
    })
}

/// Removes the node matching `pred` anywhere in the tree and returns it.
pub fn remove_where(
    nodes: &mut Vec<PinnedNode>,
    pred: &dyn Fn(&PinnedNode) -> bool,
) -> Option<PinnedNode> {
    if let Some(i) = nodes.iter().position(pred) {
        return Some(nodes.remove(i));
    }
    for node in nodes.iter_mut() {
        if let PinnedNode::Folder { children, .. } = node {
            if let Some(found) = remove_where(children, pred) {
                return Some(found);
            }
        }
    }
    None
}

pub fn is_tab(t: TabId) -> impl Fn(&PinnedNode) -> bool {
    move |n| matches!(n, PinnedNode::Tab(x) if *x == t)
}

pub fn is_folder(f: FolderId) -> impl Fn(&PinnedNode) -> bool {
    move |n| matches!(n, PinnedNode::Folder { id, .. } if *id == f)
}

/// Replaces folder `fid` with its children, in place.
pub fn dissolve_folder(nodes: &mut Vec<PinnedNode>, fid: FolderId) -> bool {
    if let Some(i) = nodes.iter().position(is_folder(fid)) {
        if let PinnedNode::Folder { children, .. } = nodes.remove(i) {
            for (k, c) in children.into_iter().enumerate() {
                nodes.insert(i + k, c);
            }
        }
        return true;
    }
    nodes.iter_mut().any(|n| match n {
        PinnedNode::Folder { children, .. } => dissolve_folder(children, fid),
        _ => false,
    })
}
