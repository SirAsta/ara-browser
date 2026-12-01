//! Platform-specific polish. Every function has a no-op fallback so the
//! shell compiles and runs everywhere.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(not(target_os = "macos"))]
mod fallback {
    use tauri::{AppHandle, Runtime, Webview};
    pub fn style_page<R: Runtime>(_wv: &Webview<R>) {}
    pub fn bring_to_front<R: Runtime>(_wv: &Webview<R>) {}
    pub fn guard_webview<R: Runtime>(_wv: &Webview<R>) {}
    pub fn probe_cursor_guard<R: Runtime>(_wv: &Webview<R>, _x: f64, _y: f64) -> (bool, bool) {
        (true, true)
    }
    pub fn update_content_rules<R: Runtime>(_app: &AppHandle<R>) {}
    pub fn snapshot_jpeg<R: Runtime>(
        _wv: &Webview<R>,
        _w: f64,
        _done: impl FnOnce(Vec<u8>) + Send + 'static,
    ) {
    }
    pub fn place_traffic_lights<R: Runtime>(_w: &tauri::Window<R>, _left: f64, _center_y: f64) {}
    pub fn set_traffic_lights_visible<R: Runtime>(_w: &tauri::Window<R>, _visible: bool) {}
    pub fn import_cookies<R: Runtime>(
        _app: &AppHandle<R>,
        _profile_key: &str,
        _cookies: Vec<ara_import::chromium::Cookie>,
    ) {
    }
    pub fn rules_ready() -> bool {
        true
    }
}
#[cfg(not(target_os = "macos"))]
pub use fallback::*;
