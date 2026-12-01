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

const PROBE: &str = "window.__ad = 'pending'; window.__ok = 'pending';\
fetch('https://securepubads.g.doubleclick.net/tag/js/gpt.js', { mode: 'no-cors' }).then(() => window.__ad = 'loaded', () => window.__ad = 'blocked');\
fetch('https://example.com/?probe=1', { mode: 'no-cors' }).then(() => window.__ok = 'loaded', () => window.__ok = 'blocked');";

/// Serves a minimal login page on a free local port; returns the port.
fn serve_login_page() -> u16 {
    use std::io::{Read, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let body = "<!doctype html><title>Sign in</title><form method=post action=/done><input name=username autocomplete=username><input type=password name=password><button type=submit>Sign in</button></form>";
            let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body);
        }
    });
    port
}

fn eval_active<R: Runtime>(app: &AppHandle<R>, js: &'static str) -> String {
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    on_main(app, move |a| {
        if let Some(t) = shared(a).lock().unwrap().ws.active_tab() {
            if let Some(wv) = a.get_webview(&engine::tab_label(t)) {
                let _ = wv.eval_with_callback(js, move |r| {
                    let _ = tx.send(r);
                });
            }
        }
    });
    rx.recv_timeout(Duration::from_secs(5)).unwrap_or_default()
}

fn active<R: Runtime>(a: &AppHandle<R>) -> ara_kernel::TabId {
    shared(a)
        .lock()
        .unwrap()
        .ws
        .active_tab()
        .expect("an active tab")
}

fn check(name: &str, ok: bool, detail: impl std::fmt::Display) -> bool {
    eprintln!(
        "SELFTEST {} {name}: {detail}",
        if ok { "PASS" } else { "FAIL" }
    );
    ok
}

/// `ARA_PERF_URLS=a,b,c` opens each URL as a Today tab, one every 1.5 s, so
/// `scripts/perf.sh` can measure memory with a realistic tab load.
pub fn spawn_perf<R: Runtime>(app: AppHandle<R>, urls: String) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(2000));
        for u in urls.split(',').map(str::trim).filter(|u| !u.is_empty()) {
            let u = u.to_string();
            on_main(&app, move |a| actions::open_url(a, &u, false, false));
            std::thread::sleep(Duration::from_millis(1500));
        }
        eprintln!("PERF opened all tabs");
    });
}

/// Sites used by `ARA_BENCH`: a mix of light and heavy real pages.
const BENCH_SITES: &[&str] = &[
    "https://example.com/",
    "https://en.wikipedia.org/wiki/Web_browser",
    "https://news.ycombinator.com/",
    "https://github.com/rust-lang/rust",
    "https://developer.mozilla.org/en-US/docs/Web/CSS",
    "https://www.bbc.com/news",
    "https://www.theverge.com/",
    "https://www.reddit.com/r/rust/",
    "https://www.nytimes.com/",
    "https://www.youtube.com/",
];

/// `ARA_BENCH=1` measures startup, New Tab, tab switching and real page
/// loads in the running app, prints a Markdown report, and quits.
pub fn spawn_bench<R: Runtime>(app: AppHandle<R>) {
    std::thread::spawn(move || {
        let wait = |ms: u64| std::thread::sleep(Duration::from_millis(ms));
        let mut waited = 0;
        while on_main(&app, |a| {
            shared(a).lock().unwrap().chrome_ready_ms.is_none()
        }) && waited < 20_000
        {
            wait(20);
            waited += 20;
        }
        let ready = on_main(&app, |a| shared(a).lock().unwrap().chrome_ready_ms).unwrap_or(0);
        wait(1500);

        let ntp_us = on_main(&app, |a| {
            let t = std::time::Instant::now();
            actions::new_tab(a);
            t.elapsed().as_micros()
        });

        // New Tab, type "hi" quickly, press Enter: how long until results appear.
        let mut quick = vec![];
        for q in ["hi", "weather", "rust"] {
            on_main(&app, |a| actions::new_tab(a));
            wait(800);
            let mut typed = String::new();
            for ch in q.chars() {
                typed.push(ch);
                let t = typed.clone();
                on_main(&app, move |a| actions::prerender(a, &t));
                wait(70);
            }
            let qq = q.to_string();
            let tab = on_main(&app, move |a| {
                actions::open_input(a, &qq, true);
                shared(a).lock().unwrap().ws.active_tab()
            });
            let Some(tab) = tab else { continue };
            let mut t = 0;
            let paint = loop {
                let l = on_main(&app, move |a| {
                    shared(a).lock().unwrap().loads.get(&tab).copied()
                });
                if let Some(l) = l.filter(|l| l.paint_ms > 0) {
                    break l.paint_ms;
                }
                if t > 15_000 {
                    break 0;
                }
                wait(25);
                t += 25;
            };
            quick.push((q.to_string(), paint));
            wait(500);
        }

        // Typed in the Command Bar, paused, pressed Enter: the page was pre-loaded.
        let mut instant = vec![];
        for url in [
            "https://en.wikipedia.org/wiki/Rust_(programming_language)",
            "https://github.com/tauri-apps/tauri",
            "https://www.theverge.com/tech",
        ] {
            let u = url.to_string();
            on_main(&app, move |a| actions::prerender(a, &u));
            wait(2500);
            let u = url.to_string();
            let (tab, us) = on_main(&app, move |a| {
                let t = std::time::Instant::now();
                actions::open_url(a, &u, false, false);
                (
                    shared(a).lock().unwrap().ws.active_tab(),
                    t.elapsed().as_micros(),
                )
            });
            if let Some(t) = tab {
                let ms = on_main(&app, move |a| {
                    shared(a).lock().unwrap().loads.get(&t).map(|l| l.total_ms)
                })
                .unwrap_or(0);
                instant.push((url.to_string(), us, ms));
            }
            wait(300);
        }

        let mut rows = vec![];
        let mut loaded = vec![];
        for url in BENCH_SITES {
            let u = url.to_string();
            let tab = on_main(&app, move |a| {
                actions::open_url(a, &u, false, false);
                shared(a).lock().unwrap().ws.active_tab()
            });
            let Some(tab) = tab else { continue };
            let mut t = 0;
            let timing = loop {
                let got = on_main(&app, move |a| {
                    shared(a).lock().unwrap().loads.get(&tab).copied()
                });
                if let Some(l) = got.filter(|l| l.load_ms > 0) {
                    break Some(l);
                }
                if t > 20_000 {
                    break got;
                }
                wait(50);
                t += 50;
            };
            if let Some(l) = timing {
                rows.push((url.to_string(), l));
                loaded.push(tab);
            }
            wait(400);
        }

        let mut switches = vec![];
        for pair in loaded.windows(2).take(6) {
            let (from, to) = (pair[0], pair[1]);
            on_main(&app, move |a| actions::with(a, |s| s.ws.activate(from)));
            wait(150);
            let us = on_main(&app, move |a| {
                let t = std::time::Instant::now();
                actions::with(a, |s| s.ws.activate(to));
                t.elapsed().as_micros()
            });
            switches.push(us);
            wait(150);
        }
        let median = |v: &mut Vec<u64>| {
            v.sort();
            v.get(v.len() / 2).copied().unwrap_or(0)
        };
        let mut totals: Vec<u64> = rows.iter().map(|r| r.1.total_ms).collect();
        let mut sw: Vec<u64> = switches.iter().map(|x| *x as u64).collect();

        let mut out = String::new();
        out.push_str("## Ara benchmark\n\n| Metric | Result |\n|---|---|\n");
        out.push_str(&format!("| Launch to UI ready | {ready} ms |\n"));
        out.push_str(&format!(
            "| Open a New Tab | {:.2} ms |\n",
            ntp_us as f64 / 1000.0
        ));
        out.push_str(&format!(
            "| Switch tabs (median) | {:.2} ms |\n",
            median(&mut sw) as f64 / 1000.0
        ));
        out.push_str(&format!(
            "| Page load, click to loaded (median of {}) | {} ms |\n",
            rows.len(),
            median(&mut totals)
        ));
        out.push_str("\n### New Tab → type quickly → Enter (search results on screen)\n\n| Search | Enter → first paint |\n|---|---|\n");
        for (q, ms) in &quick {
            out.push_str(&format!("| \"{q}\" | {ms} ms |\n"));
        }
        out.push_str("\n### Typed, then Enter (page pre-loaded while typing)\n\n| Page | Enter → on screen |\n|---|---|\n");
        for (u, us, ms) in &instant {
            let host = url::Url::parse(u)
                .ok()
                .and_then(|x| x.host_str().map(String::from))
                .unwrap_or_default();
            let shown = if *ms > 0 {
                *ms as f64
            } else {
                *us as f64 / 1000.0
            };
            out.push_str(&format!("| {host} | {shown:.1} ms |\n"));
        }
        out.push_str("\n### Cold loads (nothing pre-loaded)\n\n| Page | Click → loaded | Server response | Content ready | Fully loaded |\n|---|---|---|---|---|\n");
        for (u, l) in &rows {
            let host = url::Url::parse(u)
                .ok()
                .and_then(|x| x.host_str().map(String::from))
                .unwrap_or_default();
            out.push_str(&format!(
                "| {host} | {} ms | {} ms | {} ms | {} ms |\n",
                l.total_ms, l.ttfb_ms, l.dcl_ms, l.load_ms
            ));
        }
        println!("{out}");
        if let Ok(path) = std::env::var("ARA_BENCH_OUT") {
            let _ = std::fs::write(path, &out);
        }
        on_main(&app, |a| a.exit(0));
    });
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

        let mut waited = 0;
        while !on_main(&app, |_| crate::platform::rules_ready()) && waited < 90_000 {
            wait(500);
            waited += 500;
        }
        ok &= check(
            "Shield rules compiled",
            on_main(&app, |_| crate::platform::rules_ready()),
            format!("{waited}ms"),
        );
        on_main(&app, |a| {
            if let Some(t) = shared(a).lock().unwrap().ws.active_tab() {
                if let Some(wv) = a.get_webview(&engine::tab_label(t)) {
                    let _ = wv.eval(PROBE);
                }
            }
        });
        wait(3000);
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        on_main(&app, move |a| {
            if let Some(t) = shared(a).lock().unwrap().ws.active_tab() {
                if let Some(wv) = a.get_webview(&engine::tab_label(t)) {
                    let _ = wv.eval_with_callback(
                        "JSON.stringify([window.__ad, window.__ok])",
                        move |r| {
                            let _ = tx.send(r);
                        },
                    );
                }
            }
        });
        let probe = rx.recv_timeout(Duration::from_secs(5)).unwrap_or_default();
        let clean = probe.replace('\\', "");
        ok &= check(
            "ad request blocked, normal request allowed",
            clean.contains(r#""blocked","loaded""#),
            &probe,
        );

        on_main(&app, |a| {
            actions::open_url(a, "https://www.iana.org/help/example-domains", false, false)
        });
        wait(4000);
        let (guarded, over_page, over_sidebar) = on_main(&app, |a| {
            let vp = shared(a).lock().unwrap().viewport;
            let chrome = a.get_webview(engine::MAIN).expect("chrome webview");
            let (ok, page) =
                crate::platform::probe_cursor_guard(&chrome, vp.x + vp.w / 2.0, vp.y + vp.h / 2.0);
            let (_, side) = crate::platform::probe_cursor_guard(&chrome, 40.0, 300.0);
            (ok, page, side)
        });
        ok &= check(
            "chrome ignores the mouse over pages (no cursor flicker)",
            guarded && over_page && !over_sidebar,
            format!("guarded={guarded} over_page={over_page} over_sidebar={over_sidebar}"),
        );

        on_main(&app, |a| crate::menu::run_action(a, "split"));
        wait(800);
        let visible = on_main(&app, |a| shared(a).lock().unwrap().ws.on_screen().len());
        ok &= check(
            "split view shows two panes",
            visible == 2,
            format!("visible={visible}"),
        );
        on_main(&app, |a| crate::menu::run_action(a, "unsplit"));

        let pinned_host = {
            on_main(&app, |a| {
                actions::with(a, |s| {
                    let t = s.ws.active_tab().unwrap();
                    let _ = s.ws.pin(t, None);
                })
            });
            on_main(&app, |a| {
                let t = active(a);
                if let Some(wv) = a.get_webview(&engine::tab_label(t)) {
                    let _ = wv.navigate("https://www.iana.org/domains/reserved".parse().unwrap());
                }
            });
            wait(5000);
            let (tx, rx) = std::sync::mpsc::channel::<String>();
            on_main(&app, move |a| {
                let t = active(a);
                if let Some(wv) = a.get_webview(&engine::tab_label(t)) {
                    let _ = wv.eval_with_callback("String(window.__araPinnedHost)", move |r| {
                        let _ = tx.send(r);
                    });
                }
            });
            let r = rx.recv_timeout(Duration::from_secs(5)).unwrap_or_default();
            on_main(&app, |a| {
                actions::with(a, |s| {
                    let t = s.ws.active_tab().unwrap();
                    let _ = s.ws.unpin(t);
                })
            });
            r
        };
        ok &= check(
            "pinning a live tab survives navigation",
            pinned_host.contains("iana.org"),
            &pinned_host,
        );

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
            if let Some(wv) = a.get_webview("little-1-page") {
                let _ = wv.eval(PROBE);
            }
        });
        wait(3000);
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        on_main(&app, move |a| {
            if let Some(wv) = a.get_webview("little-1-page") {
                let _ =
                    wv.eval_with_callback("JSON.stringify([window.__ad, window.__ok])", move |r| {
                        let _ = tx.send(r);
                    });
            }
        });
        let probe = rx.recv_timeout(Duration::from_secs(5)).unwrap_or_default();
        ok &= check(
            "Little Window pages are shielded",
            probe.replace('\\', "").contains(r#""blocked","loaded""#),
            &probe,
        );

        // Passwords: a local login page, a saved login, autofill and save prompt.
        let port = serve_login_page();
        let origin = format!("http://127.0.0.1:{port}");
        let saved = on_main(&app, {
            let origin = origin.clone();
            move |a| {
                crate::passwords::vault(a)
                    .map(|v| v.save(&origin, "sam", "pw1").is_ok())
                    .unwrap_or(false)
            }
        });
        ok &= check("password vault opens and saves", saved, saved);
        let login_url = format!("{origin}/login");
        on_main(&app, {
            let u = login_url.clone();
            move |a| actions::open_url(a, &u, false, false)
        });
        wait(3000);
        let armed = eval_active(&app, "String(window.__araArmed)");
        ok &= check(
            "login form gets autofill armed",
            armed.contains("true"),
            &armed,
        );
        let _ = eval_active(&app, "sessionStorage.setItem('__ara_login', JSON.stringify({o: location.origin, u: 'new-user', p: 'pw2'})); 'ok'");
        on_main(&app, |a| {
            let tab = shared(a).lock().unwrap().ws.active_tab();
            if let Some(t) = tab {
                actions::poll(a, t);
            }
        });
        wait(800);
        let pending = crate::passwords::pending_username();
        ok &= check(
            "submitted login triggers save prompt",
            pending.as_deref() == Some("new-user"),
            format!("{pending:?}"),
        );
        let recorded = on_main(&app, {
            let u = login_url.clone();
            move |a| {
                shared(a)
                    .lock()
                    .unwrap()
                    .store
                    .as_ref()
                    .is_some_and(|s| s.top_history(50).iter().any(|h| h.url == u))
            }
        });
        ok &= check("visits are recorded in history", recorded, recorded);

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
