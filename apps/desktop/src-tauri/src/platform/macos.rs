use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject};
use objc2_foundation::{NSError, NSString};
use tauri::{AppHandle, Manager, Runtime, Webview};

use crate::actions::shared;

/// Corner radius of the content card, matching the chrome's CSS token.
pub const CARD_RADIUS: f64 = 10.0;

/// WebKit rejects content rule lists over 150k rules; Safari blockers use ~50k chunks.
const RULES_PER_LIST: usize = 50_000;

thread_local! {
    /// Compiled WKContentRuleLists, owned by the main thread.
    static RULES: RefCell<Vec<Retained<AnyObject>>> = const { RefCell::new(Vec::new()) };
    static RULE_IDS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// Rounds a page webview's corners so it sits inside the content card, and
/// attaches Ara's content blocking rules.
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
        attach_rules(view);
    });
}

unsafe fn attach_rules(view: *mut AnyObject) {
    let config: *mut AnyObject = msg_send![view, configuration];
    if config.is_null() {
        return;
    }
    let ucc: *mut AnyObject = msg_send![config, userContentController];
    if ucc.is_null() {
        return;
    }
    let _: () = msg_send![ucc, removeAllContentRuleLists];
    RULES.with(|r| {
        for list in r.borrow().iter() {
            let _: () = msg_send![ucc, addContentRuleList: &**list];
        }
    });
}

/// True once WebKit content rules are compiled and attached.
pub fn rules_ready() -> bool {
    RULES.with(|r| !r.borrow().is_empty())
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

fn chunks(json: &str) -> Vec<String> {
    let rules: Vec<serde_json::Value> = serde_json::from_str(json).unwrap_or_default();
    let relax = rules
        .last()
        .filter(|r| r["action"]["type"] == "ignore-previous-rules")
        .cloned();
    let body = if relax.is_some() {
        &rules[..rules.len() - 1]
    } else {
        &rules[..]
    };
    body.chunks(RULES_PER_LIST)
        .map(|c| {
            let mut v = c.to_vec();
            v.extend(relax.clone());
            serde_json::to_string(&v).unwrap_or_else(|_| "[]".into())
        })
        .collect()
}

fn rule_store() -> *mut AnyObject {
    match AnyClass::get(c"WKContentRuleListStore") {
        Some(cls) => unsafe { msg_send![cls, defaultStore] },
        None => std::ptr::null_mut(),
    }
}

/// Recompiles (or loads cached) WebKit content rule lists from the Shield
/// and attaches them to every page webview. Work happens off the main thread
/// except for the WebKit calls.
pub fn update_content_rules<R: Runtime>(app: &AppHandle<R>) {
    let app = app.clone();
    std::thread::spawn(move || {
        let source = shared(&app).lock().unwrap().shield.rule_source();
        let json = source.network_rules_json();
        let parts = chunks(&json);
        let h = app.clone();
        let _ = app.run_on_main_thread(move || install(h, parts));
    });
}

fn install<R: Runtime>(app: AppHandle<R>, parts: Vec<String>) {
    let store = rule_store();
    if store.is_null() || parts.is_empty() {
        return;
    }
    let started = std::time::Instant::now();
    let n = parts.len();
    let ids: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(i, j)| {
            let mut h = DefaultHasher::new();
            j.hash(&mut h);
            format!("ara-shield-{:016x}-{i}", h.finish())
        })
        .collect();
    let results: Rc<RefCell<Vec<Option<Retained<AnyObject>>>>> =
        Rc::new(RefCell::new(vec![None; n]));
    let remaining = Rc::new(RefCell::new(n));

    for (i, json) in parts.into_iter().enumerate() {
        let id = ids[i].clone();
        let finish = {
            let results = results.clone();
            let remaining = remaining.clone();
            let app = app.clone();
            let ids = ids.clone();
            Rc::new(move |list: *mut AnyObject| {
                if let Some(l) = unsafe { Retained::retain(list) } {
                    results.borrow_mut()[i] = Some(l);
                }
                *remaining.borrow_mut() -= 1;
                if *remaining.borrow() == 0 {
                    let lists: Vec<_> = results.borrow_mut().drain(..).flatten().collect();
                    eprintln!(
                        "ara: shield ready, {} rule lists in {:?}",
                        lists.len(),
                        started.elapsed()
                    );
                    RULES.with(|r| *r.borrow_mut() = lists);
                    retire_old_lists(&ids);
                    apply_all(&app);
                }
            })
        };
        let compile = {
            let finish = finish.clone();
            let id = id.clone();
            RcBlock::new(move |list: *mut AnyObject, err: *mut NSError| {
                if list.is_null() {
                    let msg = unsafe { err.as_ref() }
                        .map(|e| e.localizedDescription().to_string())
                        .unwrap_or_default();
                    eprintln!("ara: shield compile failed for {id}: {msg}");
                    finish(std::ptr::null_mut());
                    return;
                }
                finish(list);
            })
        };
        let lookup = {
            let id = id.clone();
            RcBlock::new(move |list: *mut AnyObject, _err: *mut NSError| {
                if !list.is_null() {
                    finish(list);
                    return;
                }
                let store = rule_store();
                let ns_id = NSString::from_str(&id);
                let ns_json = NSString::from_str(&json);
                unsafe {
                    let _: () = msg_send![
                        store,
                        compileContentRuleListForIdentifier: &*ns_id,
                        encodedContentRuleList: &*ns_json,
                        completionHandler: &*compile
                    ];
                }
            })
        };
        let ns_id = NSString::from_str(&id);
        unsafe {
            let _: () = msg_send![store, lookUpContentRuleListForIdentifier: &*ns_id, completionHandler: &*lookup];
        }
    }
}

/// Removes compiled lists from previous Shield states so they don't pile up on disk.
fn retire_old_lists(current: &[String]) {
    let old = RULE_IDS.with(|r| std::mem::replace(&mut *r.borrow_mut(), current.to_vec()));
    let store = rule_store();
    if store.is_null() {
        return;
    }
    for id in old.into_iter().filter(|o| !current.contains(o)) {
        let ns_id = NSString::from_str(&id);
        let done = RcBlock::new(|_err: *mut NSError| {});
        unsafe {
            let _: () = msg_send![store, removeContentRuleListForIdentifier: &*ns_id, completionHandler: &*done];
        }
    }
}

fn apply_all<R: Runtime>(app: &AppHandle<R>) {
    for (label, wv) in app.webviews() {
        if label.starts_with("tab-") || label == crate::engine::PEEK || label.ends_with("-page") {
            let _ = wv.with_webview(|pw| unsafe { attach_rules(pw.inner() as *mut AnyObject) });
        }
    }
}
