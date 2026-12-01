//! Ara workspace kernel: Profiles, Spaces, Favorites / Pinned / Today,
//! split view, tab sleep and auto-archive. Pure data, no UI.

mod model;
mod tree;
mod ui;
mod workspace;

pub use model::*;
pub use ui::*;
pub use workspace::Workspace;
