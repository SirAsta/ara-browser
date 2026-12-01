//! The native menu bar. Menu accelerators work no matter which webview has
//! focus, so every browser shortcut lives here.

use ara_kernel::{Placement, Theme, Zone};
use tauri::menu::{AboutMetadata, Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager, Runtime};

use crate::actions::{self, with};
use crate::little;
use crate::state::Overlay;

fn item<R: Runtime>(
    app: &AppHandle<R>,
    id: &str,
    text: &str,
    accel: Option<&str>,
) -> tauri::Result<MenuItem<R>> {
    MenuItem::with_id(app, id, text, true, accel)
}

pub fn build<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let app_menu = Submenu::with_items(
        app,
        "Ara",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("About Ara"), Some(AboutMetadata::default()))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, None)?,
            &PredefinedMenuItem::hide_others(app, None)?,
            &PredefinedMenuItem::show_all(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::quit(app, None)?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        "File",
        true,
        &[
            &item(app, "new-tab", "New Tab", Some("CmdOrCtrl+T"))?,
            &item(app, "open-location", "Open Location…", Some("CmdOrCtrl+L"))?,
            &item(app, "little", "New Little Window", Some("Alt+CmdOrCtrl+N"))?,
            &PredefinedMenuItem::separator(app)?,
            &item(app, "close-tab", "Close Tab", Some("CmdOrCtrl+W"))?,
            &item(
                app,
                "reopen",
                "Reopen Closed Tab",
                Some("Shift+CmdOrCtrl+T"),
            )?,
            &PredefinedMenuItem::separator(app)?,
            &item(
                app,
                "copy-clean",
                "Copy Clean URL",
                Some("Shift+CmdOrCtrl+C"),
            )?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &PredefinedMenuItem::undo(app, None)?,
            &PredefinedMenuItem::redo(app, None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
        ],
    )?;
    let placement = Submenu::with_items(
        app,
        "Tabs Position",
        true,
        &[
            &item(app, "placement-left", "Left", Some("Ctrl+CmdOrCtrl+1"))?,
            &item(app, "placement-right", "Right", Some("Ctrl+CmdOrCtrl+2"))?,
            &item(app, "placement-top", "Top", Some("Ctrl+CmdOrCtrl+3"))?,
            &item(app, "placement-bottom", "Bottom", Some("Ctrl+CmdOrCtrl+4"))?,
        ],
    )?;
    let theme = Submenu::with_items(
        app,
        "Appearance",
        true,
        &[
            &item(app, "theme-system", "System", None)?,
            &item(app, "theme-light", "Light", None)?,
            &item(app, "theme-dark", "Dark", None)?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            &item(app, "toggle-sidebar", "Toggle Sidebar", Some("CmdOrCtrl+S"))?,
            &item(app, "focus", "Focus Mode", Some("Shift+CmdOrCtrl+F"))?,
            &placement,
            &theme,
            &PredefinedMenuItem::separator(app)?,
            &item(app, "split", "Split View", Some("Ctrl+Shift+Equal"))?,
            &item(app, "unsplit", "Close Split", Some("Ctrl+Shift+Minus"))?,
            &PredefinedMenuItem::separator(app)?,
            &item(app, "reload", "Reload Page", Some("CmdOrCtrl+R"))?,
            &PredefinedMenuItem::fullscreen(app, None)?,
        ],
    )?;
    let history = Submenu::with_items(
        app,
        "History",
        true,
        &[
            &item(app, "back", "Back", Some("CmdOrCtrl+["))?,
            &item(app, "forward", "Forward", Some("CmdOrCtrl+]"))?,
        ],
    )?;
    let tabs = Submenu::with_items(
        app,
        "Tabs",
        true,
        &[
            &item(app, "pin", "Pin / Unpin Tab", Some("CmdOrCtrl+D"))?,
            &item(app, "favorite", "Add to Favorites", None)?,
            &item(app, "clear-today", "Clear Today", Some("Shift+CmdOrCtrl+K"))?,
            &PredefinedMenuItem::separator(app)?,
            &item(app, "next-space", "Next Space", Some("Alt+CmdOrCtrl+Right"))?,
            &item(
                app,
                "prev-space",
                "Previous Space",
                Some("Alt+CmdOrCtrl+Left"),
            )?,
            &item(app, "new-space", "New Space…", None)?,
        ],
    )?;
    let shield = Submenu::with_items(
        app,
        "Shield",
        true,
        &[
            &item(app, "relax", "Allow Ads and Trackers on This Site", None)?,
            &item(app, "zap", "Zap Element…", Some("Alt+CmdOrCtrl+Z"))?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "Window",
        true,
        &[
            &PredefinedMenuItem::minimize(app, None)?,
            &PredefinedMenuItem::maximize(app, None)?,
        ],
    )?;
    Menu::with_items(
        app,
        &[
            &app_menu, &file, &edit, &view, &history, &tabs, &shield, &window,
        ],
    )
}

fn focused_little<R: Runtime>(app: &AppHandle<R>) -> Option<String> {
    app.webview_windows()
        .into_iter()
        .find(|(label, w)| label.starts_with("little-") && w.is_focused().unwrap_or(false))
        .map(|(label, _)| label)
}

fn set_placement<R: Runtime>(app: &AppHandle<R>, p: Placement) {
    with(app, |s| s.ws.settings.placement = p);
}

/// Runs a menu or Command Bar action by id.
pub fn run_action<R: Runtime>(app: &AppHandle<R>, id: &str) {
    match id {
        "new-tab" => actions::new_tab(app),
        "open-location" => actions::open_command_bar(app, true),
        "little" => little::open(app, None),
        "close-tab" => {
            if let Some(l) = focused_little(app) {
                if let Some(w) = app.get_window(&l) {
                    let _ = w.close();
                }
                return;
            }
            let peek_open = actions::shared(app).lock().unwrap().overlay != Overlay::None;
            if peek_open {
                actions::set_overlay(app, Overlay::None);
            } else {
                with(app, |s| {
                    if let Some(t) = s.ws.active_tab() {
                        s.ws.close_tab(t);
                    }
                });
            }
        }
        "reopen" => with(app, |s| {
            s.ws.restore_archived(0);
        }),
        "copy-clean" => {
            if let Some(u) = actions::clean_active_url(app) {
                use tauri_plugin_clipboard_manager::ClipboardExt;
                let _ = app.clipboard().write_text(u);
                let _ = app.emit("ara-toast", "Copied clean URL");
            }
        }
        "toggle-sidebar" => with(app, |s| s.ws.settings.autohide = !s.ws.settings.autohide),
        "focus" => with(app, |s| s.focus_mode = !s.focus_mode),
        "placement-left" => set_placement(app, Placement::Left),
        "placement-right" => set_placement(app, Placement::Right),
        "placement-top" => set_placement(app, Placement::Top),
        "placement-bottom" => set_placement(app, Placement::Bottom),
        "theme-system" => with(app, |s| s.ws.settings.theme = Theme::System),
        "theme-light" => with(app, |s| s.ws.settings.theme = Theme::Light),
        "theme-dark" => with(app, |s| s.ws.settings.theme = Theme::Dark),
        "split" => with(app, |s| {
            let Some(a) = s.ws.active_tab() else { return };
            let space = s.ws.active_space;
            let today =
                s.ws.space(space)
                    .map(|sp| sp.today.clone())
                    .unwrap_or_default();
            let panes =
                s.ws.split_of(a)
                    .map(|sp| sp.panes.clone())
                    .unwrap_or_default();
            if let Some(b) = today.into_iter().find(|t| *t != a && !panes.contains(t)) {
                let _ = s.ws.split(a, b);
            }
        }),
        "unsplit" => with(app, |s| {
            if let Some(a) = s.ws.active_tab() {
                let others: Vec<_> =
                    s.ws.split_of(a)
                        .map(|sp| sp.panes.clone())
                        .unwrap_or_default();
                for t in others {
                    s.ws.unsplit_pane(t);
                }
            }
        }),
        "reload" => actions::reload(app),
        "back" => {
            if let Some(l) = focused_little(app) {
                little::history(app, &l, -1)
            } else {
                actions::history(app, -1)
            }
        }
        "forward" => {
            if let Some(l) = focused_little(app) {
                little::history(app, &l, 1)
            } else {
                actions::history(app, 1)
            }
        }
        "pin" => with(app, |s| {
            if let Some(t) = s.ws.active_tab() {
                let _ = match s.ws.zone_of(t) {
                    Some(Zone::Today) => s.ws.pin(t, None),
                    _ => s.ws.unpin(t),
                };
            }
        }),
        "favorite" => with(app, |s| {
            if let Some(t) = s.ws.active_tab() {
                let _ = s.ws.add_favorite(t);
            }
        }),
        "clear-today" => with(app, |s| {
            let sp = s.ws.active_space;
            s.ws.clear_today(sp);
        }),
        "next-space" | "prev-space" => {
            let d = if id == "next-space" { 1 } else { -1 };
            with(app, |s| {
                let n = s.ws.spaces.len() as i64;
                if let Some(i) = s.ws.spaces.iter().position(|sp| sp.id == s.ws.active_space) {
                    let id = s.ws.spaces[((i as i64 + d).rem_euclid(n)) as usize].id;
                    s.ws.switch_space(id);
                }
            });
        }
        "new-space" => {
            let _ = app.emit("ara-new-space", ());
        }
        "relax" => actions::toggle_relax(app),
        "import-dia" | "import-chrome" | "import-arc" | "import-brave" => {
            let _ = app.emit(
                "ara-toast",
                "Importing… macOS may ask to allow Keychain access",
            );
            crate::import::start(app, id.trim_start_matches("import-"));
        }
        "zap" => actions::start_zap(app),
        _ => {}
    }
}
