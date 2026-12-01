//! The Ara desktop shell: a native window whose chrome is a SolidJS UI and
//! whose pages are native child webviews driven by the Rust kernel.

mod actions;
mod commands;
mod engine;
mod github;
mod import;
mod layout;
mod little;
mod menu;
mod page;
mod passwords;
mod platform;
mod selftest;
mod state;

use std::sync::Mutex;
use std::time::Duration;

use ara_kernel::Workspace;
use ara_rules::Rule;
use ara_shield::Shield;
use ara_store::Store;
use tauri::{Manager, RunEvent, WebviewUrl, WebviewWindowBuilder};

use crate::state::App;

fn load_state(app: &tauri::AppHandle) -> App {
    let dir = std::env::var_os("ARA_DATA_DIR")
        .map(std::path::PathBuf::from)
        .or_else(|| app.path().app_data_dir().ok());
    let store = dir
        .as_ref()
        .and_then(|dir| Store::open(&dir.join("ara.db")).ok());
    let mut ws = store
        .as_ref()
        .and_then(|s| s.load_workspace())
        .unwrap_or_else(Workspace::new_default);
    ws.set_now(state::now_ms());
    if let Some(ms) = std::env::var("ARA_SLEEP_AFTER_MS")
        .ok()
        .and_then(|v| v.parse().ok())
    {
        ws.settings.sleep_after_ms = ms;
    }
    // Only what is on screen comes back live; everything else wakes on demand.
    let on_screen = ws.on_screen();
    let ids: Vec<_> = ws.tabs.keys().copied().collect();
    for t in ids {
        if !on_screen.contains(&t) {
            ws.mark_sleeping(t);
        }
    }
    // Lists are parsed in the background after the window is up (see run()).
    let mut shield = Shield::from_lists(&[]);
    let mut rules: Vec<Rule> = vec![];
    if let Some(s) = &store {
        for h in s.get::<Vec<String>>("shield.relaxed").unwrap_or_default() {
            shield.relax(&h);
        }
        for (host, sels) in s
            .get::<std::collections::BTreeMap<String, Vec<String>>>("shield.zaps")
            .unwrap_or_default()
        {
            for sel in sels {
                shield.zap(&host, &sel);
            }
        }
        rules = s.get("rules").unwrap_or_default();
    }
    let favicons = store
        .as_ref()
        .and_then(|s| s.get("favicons"))
        .unwrap_or_default();
    let thumbs_dir = dir.clone().map(|d| d.join("thumbs"));
    let mut app = App::new(ws, store, shield, rules);
    app.favicons = favicons;
    app.thumbs_dir = thumbs_dir;
    app
}

/// When the process started, for startup timing.
pub static BOOT: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();

pub fn run() {
    BOOT.get_or_init(std::time::Instant::now);
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .menu(menu::build)
        .on_menu_event(|app, event| menu::run_action(app, event.id().as_ref()))
        .setup(|app| {
            let trace = std::env::var_os("ARA_TRACE").is_some();
            let since = || BOOT.get().map(|b| b.elapsed().as_millis()).unwrap_or(0);
            if trace {
                eprintln!("trace: setup start {} ms", since());
            }
            let handle = app.handle().clone();
            app.manage(Mutex::new(load_state(&handle)));
            if trace {
                eprintln!("trace: state loaded {} ms", since());
            }
            {
                let h = handle.clone();
                std::thread::spawn(move || import::repair_after_load(&h));
            }
            github::start_polling(&handle);

            #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
            let mut b =
                WebviewWindowBuilder::new(app, engine::MAIN, WebviewUrl::App("index.html".into()))
                    .title("Ara")
                    .inner_size(1280.0, 820.0)
                    .min_inner_size(640.0, 420.0)
                    .transparent(true)
                    .visible(true);
            #[cfg(target_os = "macos")]
            {
                use tauri::utils::config::WindowEffectsConfig;
                use tauri::window::{Effect, EffectState};
                b = b
                    .title_bar_style(tauri::TitleBarStyle::Overlay)
                    .hidden_title(true)
                    .effects(WindowEffectsConfig {
                        effects: vec![Effect::Sidebar],
                        state: Some(EffectState::FollowsWindowActiveState),
                        radius: None,
                        color: None,
                        interactive: false,
                    });
            }
            let main = b.build()?;
            if trace {
                eprintln!("trace: window built {} ms", since());
            }
            platform::guard_webview(main.as_ref());
            platform::place_traffic_lights(&main.as_ref().window(), 18.0, 28.0);
            {
                let w = main.as_ref().window();
                main.as_ref().window().on_window_event(move |e| {
                    if matches!(
                        e,
                        tauri::WindowEvent::Resized(_)
                            | tauri::WindowEvent::Focused(_)
                            | tauri::WindowEvent::ScaleFactorChanged { .. }
                            | tauri::WindowEvent::ThemeChanged(_)
                    ) {
                        platform::place_traffic_lights(&w, 18.0, 28.0);
                    }
                });
            }
            {
                let handle = handle.clone();
                std::thread::spawn(move || {
                    let full = Shield::bundled();
                    {
                        let st = handle.state::<state::Shared>();
                        let mut s = st.lock().unwrap();
                        let mut full = full;
                        full.adopt_settings(&s.shield);
                        s.shield = full;
                    }
                    platform::update_content_rules(&handle);
                });
            }
            if std::env::var_os("ARA_SELFTEST").is_some() {
                selftest::spawn(handle.clone());
            }
            if std::env::var_os("ARA_BENCH").is_some() {
                selftest::spawn_bench(handle.clone());
            }
            if let Ok(urls) = std::env::var("ARA_PERF_URLS") {
                selftest::spawn_perf(handle.clone(), urls);
            }

            std::thread::spawn(move || {
                let mut tick: u64 = 0;
                loop {
                    std::thread::sleep(Duration::from_secs(2));
                    tick += 1;
                    let h = handle.clone();
                    let _ = handle.run_on_main_thread(move || actions::housekeeping(&h, tick));
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::state,
            commands::set_viewport,
            commands::cmd_query,
            commands::cmd_run,
            commands::open_input,
            commands::close_overlay,
            commands::new_tab,
            commands::thumbnails,
            commands::traffic_lights,
            commands::prerender,
            commands::cancel_prerender,
            commands::warm,
            commands::import_browser,
            commands::github_connect,
            commands::github_disconnect,
            commands::github_refresh,
            commands::prewarm,
            commands::open_settings,
            commands::delete_password,
            commands::relaxed_sites,
            commands::unrelax_site,
            commands::clear_history,
            commands::set_ai_key,
            commands::has_ai_key,
            commands::save_login,
            commands::passwords,
            commands::open_command_bar,
            commands::activate,
            commands::close_tab,
            commands::reset_tab,
            commands::rename_tab,
            commands::move_tab,
            commands::move_folder,
            commands::move_tab_to_space,
            commands::create_folder,
            commands::rename_folder,
            commands::delete_folder,
            commands::toggle_folder,
            commands::switch_space,
            commands::step_space,
            commands::add_space,
            commands::update_space,
            commands::remove_space,
            commands::nav,
            commands::set_settings,
            commands::set_focus_mode,
            commands::split_with,
            commands::unsplit,
            commands::restore_archived,
            commands::clear_today,
            commands::peek_promote,
            commands::peek_to_little,
            commands::shield_relax,
            commands::shield_zap,
            commands::little_open,
            commands::little_navigate,
            commands::little_promote,
            commands::little_nav,
            commands::site_searches,
        ])
        .build(tauri::generate_context!())
        .expect("failed to build Ara");

    app.run(|handle, event| match event {
        RunEvent::ExitRequested { .. } | RunEvent::Exit => {
            if let Some(st) = handle.try_state::<state::Shared>() {
                let mut s = st.lock().unwrap();
                s.dirty = true;
                s.persist();
            }
        }
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => {
            for u in urls {
                if matches!(u.scheme(), "http" | "https") {
                    little::open(handle, Some(u.to_string()));
                }
            }
        }
        _ => {}
    });
}
