use objc2::msg_send;
use objc2::runtime::AnyObject;
use tauri::{AppHandle, Runtime, Webview};

/// Corner radius of the content card, matching the chrome's CSS token.
pub const CARD_RADIUS: f64 = 10.0;

/// Rounds a page webview's corners so it sits inside the content card.
pub fn style_page<R: Runtime>(wv: &Webview<R>) {
    let _ = wv.with_webview(|pw| unsafe {
        let view = pw.inner() as *mut AnyObject;
        if view.is_null() {
            return;
        }
        let _: () = msg_send![view, setWantsLayer: true];
        let layer: *mut AnyObject = msg_send![view, layer];
        if !layer.is_null() {
            let _: () = msg_send![layer, setCornerRadius: CARD_RADIUS];
            let _: () = msg_send![layer, setMasksToBounds: true];
        }
    });
}

/// Moves a child webview above its siblings (AppKit reorders an existing
/// subview when it is added again).
pub fn bring_to_front<R: Runtime>(wv: &Webview<R>) {
    let _ = wv.with_webview(|pw| unsafe {
        let view = pw.inner() as *mut AnyObject;
        if view.is_null() {
            return;
        }
        let parent: *mut AnyObject = msg_send![view, superview];
        if parent.is_null() {
            return;
        }
        let nil: *mut AnyObject = std::ptr::null_mut();
        // NSWindowAbove = 1
        let _: () = msg_send![parent, addSubview: view, positioned: 1isize, relativeTo: nil];
    });
}

/// Network blocking on WebKit goes through WKContentRuleList; compiled in a later step.
pub fn update_content_rules<R: Runtime>(_app: &AppHandle<R>) {}
