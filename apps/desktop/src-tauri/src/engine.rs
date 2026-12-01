//! The boundary between Ara and a web engine. v0 drives the system webview
//! through Tauri (WebKit on macOS, WebView2 on Windows, WebKitGTK on Linux).
//! A CEF backend can implement the same trait later.

use ara_kernel::{Profile, TabId};
use tauri::webview::{NewWindowResponse, PageLoadEvent, WebviewBuilder};
use tauri::{AppHandle, LogicalPosition, LogicalSize, Manager, Runtime, Webview, WebviewUrl};

use crate::layout::Rect;
use crate::{actions, page};

pub trait Engine {
    fn create(
        &self,
        tab: TabId,
        url: &str,
        profile: &Profile,
        init: &str,
        rect: Rect,
    ) -> Result<(), String>;
    fn navigate(&self, tab: TabId, url: &str);
    fn set_bounds(&self, tab: TabId, rect: Rect);
    fn show(&self, tab: TabId);
    fn hide(&self, tab: TabId);
    fn destroy(&self, tab: TabId);
    fn eval(&self, tab: TabId, js: &str);
    fn history(&self, tab: TabId, delta: i32);
    fn reload(&self, tab: TabId);
    fn focus(&self, tab: TabId);
}

pub const MAIN: &str = "main";
pub const OVERLAY: &str = "overlay";
pub const PEEK: &str = "peek";

pub fn tab_label(tab: TabId) -> String {
    format!("tab-{}", tab.0)
}

pub fn tab_of_label(label: &str) -> Option<TabId> {
    label.strip_prefix("tab-")?.parse().ok().map(TabId)
}

/// A stable 16-byte WebKit data-store id derived from a profile's key.
#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
pub fn store_id(data_key: &str) -> [u8; 16] {
    fn fnv(seed: u64, s: &str) -> u64 {
        let mut h = seed;
        for b in s.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h
    }
    let a = fnv(0xcbf29ce484222325, data_key).to_le_bytes();
    let b = fnv(0x84222325cbf29ce4, data_key).to_le_bytes();
    let mut out = [0u8; 16];
    out[..8].copy_from_slice(&a);
    out[8..].copy_from_slice(&b);
    out
}

pub struct TauriEngine<R: Runtime> {
    pub app: AppHandle<R>,
}

impl<R: Runtime> TauriEngine<R> {
    fn webview(&self, tab: TabId) -> Option<Webview<R>> {
        self.app.get_webview(&tab_label(tab))
    }
}

fn user_agent() -> &'static str {
    static UA: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    UA.get_or_init(|| page::safari_user_agent(page::installed_safari_version().as_deref()))
}

/// Applies Ara's isolation and page hooks to a page webview builder.
pub fn page_builder<R: Runtime>(
    app: &AppHandle<R>,
    label: String,
    url: &str,
    profile: &Profile,
    init: &str,
) -> Result<WebviewBuilder<R>, String> {
    let parsed = url::Url::parse(url).map_err(|e| e.to_string())?;
    let nav_app = app.clone();
    let nav_label = label.clone();
    let win_app = app.clone();
    let win_label = label.clone();
    let mut b = WebviewBuilder::new(label, WebviewUrl::External(parsed))
        .user_agent(user_agent())
        .initialization_script_for_all_frames(page::INIT_SCRIPT)
        .initialization_script(init)
        .on_navigation(move |u| {
            if u.scheme() == "ara" {
                if let Some(msg) = page::parse_message(u) {
                    let app = nav_app.clone();
                    let label = nav_label.clone();
                    let _ = nav_app
                        .run_on_main_thread(move || actions::page_message(&app, &label, msg));
                }
                return false;
            }
            true
        })
        .on_new_window(move |u, features| {
            if !matches!(u.scheme(), "http" | "https" | "about") {
                return NewWindowResponse::Deny;
            }
            // Sized window.open() calls are sign-in/payment popups that talk back to
            // their opener, so they get a real popup window sharing the opener's session.
            if features.size().is_some() {
                if let Some(window) = open_popup(&win_app, u.clone(), features) {
                    return NewWindowResponse::Create { window };
                }
            }
            if matches!(u.scheme(), "http" | "https") {
                let app = win_app.clone();
                let label = win_label.clone();
                let url = u.to_string();
                let _ = win_app.run_on_main_thread(move || {
                    actions::page_message(
                        &app,
                        &label,
                        page::PageMessage::Open {
                            url,
                            background: false,
                        },
                    )
                });
            }
            NewWindowResponse::Deny
        })
        .on_document_title_changed(|wv, title| {
            actions::page_title(wv.app_handle(), wv.label(), title)
        })
        .on_page_load(|wv, payload| {
            let app = wv.app_handle().clone();
            let label = wv.label().to_string();
            match payload.event() {
                PageLoadEvent::Started => {
                    actions::page_started(&app, &label, payload.url().as_str())
                }
                PageLoadEvent::Finished => {
                    actions::page_finished(&app, &label, payload.url().as_str())
                }
            }
        });

    #[cfg(any(target_os = "macos", target_os = "windows"))]
    {
        b = b.profile_identifier(store_id(&profile.data_key));
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Ok(dir) = app.path().app_data_dir() {
            b = b.data_directory(dir.join("profiles").join(&profile.data_key));
        }
    }
    Ok(b)
}

fn open_popup<R: Runtime>(
    app: &AppHandle<R>,
    url: url::Url,
    features: tauri::webview::NewWindowFeatures,
) -> Option<tauri::WebviewWindow<R>> {
    use std::sync::atomic::{AtomicU32, Ordering};
    static SEQ: AtomicU32 = AtomicU32::new(0);
    let label = format!("popup-{}", SEQ.fetch_add(1, Ordering::Relaxed));
    let title = url.host_str().unwrap_or("Ara").to_string();
    let w = tauri::WebviewWindowBuilder::new(
        app,
        label,
        WebviewUrl::External("about:blank".parse().ok()?),
    )
    .window_features(features)
    .title(title)
    .on_document_title_changed(|wv, t| {
        let _ = wv.set_title(&t);
    })
    .build()
    .ok()?;
    crate::platform::style_page(w.as_ref());
    Some(w)
}

impl<R: Runtime> Engine for TauriEngine<R> {
    fn create(
        &self,
        tab: TabId,
        url: &str,
        profile: &Profile,
        init: &str,
        rect: Rect,
    ) -> Result<(), String> {
        let window = self.app.get_window(MAIN).ok_or("no main window")?;
        let builder = page_builder(&self.app, tab_label(tab), url, profile, init)?;
        let wv = window
            .add_child(
                builder,
                LogicalPosition::new(rect.x, rect.y),
                LogicalSize::new(rect.w.max(1.0), rect.h.max(1.0)),
            )
            .map_err(|e| e.to_string())?;
        crate::platform::style_page(&wv);
        Ok(())
    }

    fn navigate(&self, tab: TabId, url: &str) {
        if let (Some(wv), Ok(u)) = (self.webview(tab), url::Url::parse(url)) {
            let _ = wv.navigate(u);
        }
    }

    fn set_bounds(&self, tab: TabId, r: Rect) {
        if let Some(wv) = self.webview(tab) {
            let _ = wv.set_position(LogicalPosition::new(r.x, r.y));
            let _ = wv.set_size(LogicalSize::new(r.w.max(1.0), r.h.max(1.0)));
        }
    }

    fn show(&self, tab: TabId) {
        if let Some(wv) = self.webview(tab) {
            let _ = wv.show();
        }
    }

    fn hide(&self, tab: TabId) {
        if let Some(wv) = self.webview(tab) {
            let _ = wv.hide();
        }
    }

    fn destroy(&self, tab: TabId) {
        if let Some(wv) = self.webview(tab) {
            let _ = wv.close();
        }
    }

    fn eval(&self, tab: TabId, js: &str) {
        if let Some(wv) = self.webview(tab) {
            let _ = wv.eval(js);
        }
    }

    fn history(&self, tab: TabId, delta: i32) {
        self.eval(tab, &format!("history.go({delta})"));
    }

    fn reload(&self, tab: TabId) {
        if let Some(wv) = self.webview(tab) {
            let _ = wv.reload();
        }
    }

    fn focus(&self, tab: TabId) {
        if let Some(wv) = self.webview(tab) {
            let _ = wv.set_focus();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_round_trip() {
        assert_eq!(tab_of_label(&tab_label(TabId(42))), Some(TabId(42)));
        assert_eq!(tab_of_label("overlay"), None);
    }

    #[test]
    fn store_ids_are_stable_and_distinct() {
        assert_eq!(store_id("ara-profile-1"), store_id("ara-profile-1"));
        assert_ne!(store_id("ara-profile-1"), store_id("ara-profile-2"));
    }
}
