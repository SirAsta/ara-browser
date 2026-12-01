//! `ARA_SELFTEST=1` drives the real app through its core flows and prints
//! the results, then quits. Used to verify the native wiring end to end.

use std::time::Duration;

use ara_kernel::{TabState, Zone};
use tauri::{AppHandle, Manager, Runtime};

use crate::actions::{self, shared};
use crate::engine;
use crate::state::Overlay;

fn on_main<R: Runtime, T: Send + 'static>(
    app: &AppHandle<R>,
    f: impl FnOnce(&AppHandle<R>) -> T + Send + 'static,
) -> T {
    let (tx, rx) = std::sync::mpsc::channel();
    let h = app.clone();
    app.run_on_main_thread(move || {
        let _ = tx.send(f(&h));
    })
    .expect("main thread");
    rx.recv().expect("main thread result")
}

fn check(name: &str, ok: bool, detail: impl std::fmt::Display) -> bool {
    eprintln!(
        "SELFTEST {} {name}: {detail}",
        if ok { "PASS" } else { "FAIL" }
    );
    ok
}

pub fn spawn<R: Runtime>(app: AppHandle<R>) {
    std::thread::spawn(move || {
        let wait = |s: u64| std::thread::sleep(Duration::from_millis(s));
        let mut ok = true;
        wait(2500);

        on_main(&app, |a| {
            actions::open_url(a, "https://example.com/", false, false)
        });
        wait(5000);
        let (title, live, has_wv) = on_main(&app, |a| {
            let st = shared(a);
            let s = st.lock().unwrap();
            let t = s.ws.active_tab();
            let title = t
                .and_then(|t| s.ws.tab(t))
                .map(|t| t.title.clone())
                .unwrap_or_default();
            (
                title,
                s.live.len(),
                t.is_some_and(|t| a.get_webview(&engine::tab_label(t)).is_some()),
            )
        });
        ok &= check(
            "page loads and reports its title",
            title == "Example Domain",
            format!("title={title:?}"),
        );
        ok &= check(
            "active tab owns a native webview",
            has_wv && live == 1,
            format!("live={live}"),
        );

        on_main(&app, |a| {
            actions::open_url(a, "https://www.iana.org/help/example-domains", false, false)
        });
        wait(4000);
        on_main(&app, |a| crate::menu::run_action(a, "split"));
        wait(800);
        let visible = on_main(&app, |a| shared(a).lock().unwrap().ws.on_screen().len());
        ok &= check(
            "split view shows two panes",
            visible == 2,
            format!("visible={visible}"),
        );
        on_main(&app, |a| crate::menu::run_action(a, "unsplit"));

        on_main(&app, |a| actions::open_command_bar(a, false));
        wait(1500);
        let overlay = on_main(&app, |a| a.get_webview(engine::OVERLAY).is_some());
        ok &= check("Command Bar overlay webview exists", overlay, overlay);
        on_main(&app, |a| actions::set_overlay(a, Overlay::None));

        let (pinned_kept, slept) = on_main(&app, |a| {
            actions::with(a, |s| {
                let t = s.ws.active_tab().unwrap();
                s.ws.pin(t, None).unwrap();
                s.ws.close_tab(t);
                t
            });
            let st = shared(a);
            let s = st.lock().unwrap();
            let t =
                s.ws.space(s.ws.active_space)
                    .map(|sp| sp.pinned.len())
                    .unwrap_or(0);
            let asleep = s.ws.tabs.values().any(|x| {
                x.state == TabState::Sleeping && s.ws.zone_of(x.id) == Some(Zone::Pinned(None))
            });
            (t, asleep)
        });
        ok &= check(
            "closing a pinned tab keeps the pin",
            pinned_kept == 1 && slept,
            format!("pinned={pinned_kept}"),
        );
        let destroyed = on_main(&app, |a| {
            let st = shared(a);
            let s = st.lock().unwrap();
            s.ws.space(s.ws.active_space)
                .and_then(|sp| match sp.pinned.first() {
                    Some(ara_kernel::PinnedNode::Tab(t)) => {
                        Some(a.get_webview(&engine::tab_label(*t)).is_none())
                    }
                    _ => None,
                })
        });
        ok &= check(
            "unloaded pinned tab released its webview",
            destroyed == Some(true),
            format!("{destroyed:?}"),
        );

        on_main(&app, |a| {
            crate::little::open(a, Some("https://example.com/".into()))
        });
        wait(2500);
        let little = on_main(&app, |a| a.get_webview("little-1-page").is_some());
        ok &= check("Little Window opens with a page", little, little);

        on_main(&app, |a| {
            let st = shared(a);
            let mut s = st.lock().unwrap();
            s.dirty = true;
            s.persist();
        });
        eprintln!("SELFTEST {}", if ok { "OK" } else { "FAILED" });
        on_main(&app, move |a| a.exit(if ok { 0 } else { 1 }));
    });
}
