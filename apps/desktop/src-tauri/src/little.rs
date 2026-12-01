//! Little Window: a small, quick browser window for lookups and for links
//! opened from other apps. Its page is not a kernel tab until promoted.

use ara_kernel::Zone;
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, Runtime, WebviewUrl, WebviewWindowBuilder,
};

use crate::actions::{self, shared};
use crate::engine;

pub const TOOLBAR_H: f64 = 44.0;

fn page_label(window: &str) -> String {
    format!("{window}-page")
}

pub fn open<R: Runtime>(app: &AppHandle<R>, url: Option<String>) {
    let label = {
        let st = shared(app);
        let mut s = st.lock().unwrap();
        s.little_seq += 1;
        format!("little-{}", s.little_seq)
    };
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut b = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("index.html#little".into()))
        .title("Ara")
        .inner_size(540.0, 720.0)
        .min_inner_size(360.0, 320.0)
        .transparent(true);
    #[cfg(target_os = "macos")]
    {
        b = b
            .title_bar_style(tauri::TitleBarStyle::Overlay)
            .hidden_title(true);
    }
    if let Ok(w) = b.build() {
        crate::platform::guard_webview(w.as_ref());
        crate::platform::place_traffic_lights(&w.as_ref().window(), 14.0, 22.0);
        let win = w.as_ref().window();
        w.as_ref().window().on_window_event(move |e| {
            if matches!(
                e,
                tauri::WindowEvent::Resized(_) | tauri::WindowEvent::Focused(_)
            ) {
                crate::platform::place_traffic_lights(&win, 14.0, 22.0);
            }
        });
        if let Some(u) = url {
            navigate(app, &label, &u);
        }
    }
}

/// Loads `url` in the Little Window `label`, creating its page on first use.
pub fn navigate<R: Runtime>(app: &AppHandle<R>, label: &str, url: &str) {
    let pl = page_label(label);
    if let Some(wv) = app.get_webview(&pl) {
        if let Ok(u) = url::Url::parse(url) {
            let _ = wv.navigate(u);
        }
        return;
    }
    let Some(window) = app.get_window(label) else {
        return;
    };
    let profile = {
        let st = shared(app);
        let s = st.lock().unwrap();
        s.ws.space(s.ws.active_space)
            .and_then(|sp| s.ws.profile(sp.profile))
            .cloned()
    };
    let Some(profile) = profile else { return };
    let size = window
        .inner_size()
        .ok()
        .zip(window.scale_factor().ok())
        .map(|(s, f)| s.to_logical::<f64>(f))
        .unwrap_or(LogicalSize::new(540.0, 720.0));
    if let Ok(b) = engine::page_builder(app, pl, url, &profile, "") {
        if let Ok(wv) = window.add_child(
            b.auto_resize(),
            LogicalPosition::new(0.0, TOOLBAR_H),
            LogicalSize::new(size.width, (size.height - TOOLBAR_H).max(1.0)),
        ) {
            crate::platform::style_page(&wv);
            let _ = wv.set_focus();
        }
    }
}

pub fn url_of<R: Runtime>(app: &AppHandle<R>, label: &str) -> Option<String> {
    app.get_webview(&page_label(label))
        .and_then(|wv| wv.url().ok())
        .map(|u| u.to_string())
}

/// Moves the Little Window's page into Today in the active Space.
pub fn promote<R: Runtime>(app: &AppHandle<R>, label: &str) {
    if let Some(u) = url_of(app, label) {
        actions::with(app, |s| {
            s.ws.open_tab(&u, Zone::Today, true);
        });
    }
    if let Some(w) = app.get_window(label) {
        let _ = w.close();
    }
    if let Some(m) = app.get_window(engine::MAIN) {
        let _ = m.set_focus();
    }
}

pub fn history<R: Runtime>(app: &AppHandle<R>, label: &str, delta: i32) {
    if let Some(wv) = app.get_webview(&page_label(label)) {
        let _ = wv.eval(format!("history.go({delta})"));
    }
}
