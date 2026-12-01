# Ara Browser — v0 design

Date: 2026-12-01
Source of truth for product intent: the "Master Build Prompt — The Ara Browser" (condensed in `docs/SPEC.md`).

## Intent

Ara is meant to be the last browser anyone has to switch from. It should be fast, calm, private and good-looking. Arc's workflow (sidebar, Spaces, Favorites/Pinned/Today, Peek, Little Window, Split View, Command Bar) is there as optional depth on top of a simple default. AI is never forced, and neither is an account. The user wants it in Rust, in a public GitHub repo, built in small and frequent commits, and as fast as possible.

## Goals for v0 (this build)

A working macOS desktop browser that already shows the product's shape. Every piece below is built in a way that also compiles for Windows and Linux:

1. Native window with a vertical sidebar and full-bleed content. Traffic lights inset into the sidebar, vibrancy material.
2. Sidebar information architecture: Favorites grid, Pinned (nested folders, renamable tabs, reset-to-home), Today (auto-archive), and Archive search.
3. Spaces and Profiles in one window. Each Profile gets its own website data store, so isolation is real. Switch with click, shortcut, or horizontal swipe/wheel.
4. Command Bar on Cmd+T: URL, search, site-search keywords (`g<Tab>`), fuzzy switching to open tabs, commands. It is never a chatbot.
5. Peek (shift-click, or the command), Little Window (⌥⌘N, plus the target for external links), and Split View (2 panes, then up to 4).
6. Clean URL copy (⇧⌘C) using a maintained list of tracking params. Known tracking params are also stripped on navigation.
7. Built-in blocker (adblock-rust, the Brave engine) with EasyList/EasyPrivacy, a per-site relax switch, and an element zapper.
8. Tab sleep: idle Today tabs have their webview destroyed and come back from a stored URL. Pinned tabs, and tabs playing audio or video, are protected.
9. Tab placement Left / Right / Top / Bottom (see below), plus Autohide/Focus. Light/Dark/System themes.
10. Local-only persistence and session restore. No account, no telemetry, no AI.

## Non-goals for v0

Sync, mobile, AI module, Boosts JS, marketplace, Chromium/CEF backend, Widevine, Chrome extensions, and signed/notarized releases.

## Anti-goals (failure even if it "works")

- Cmd+T opens anything but the Command Bar.
- Any network call to an Ara server.
- Closing a pinned tab loses the pin, or opening a link from a pinned folder replaces the folder's tab.
- Animation loops or warm hidden webviews burning CPU at idle.
- Electron.

## Constraints

- The disk has about 17 GB free, so the toolchain and build output have to stay small: no Chromium download.
- Rust is not installed yet; it goes in via rustup.
- The repo is public on GitHub under the logged-in `gh` account, and is MIT/Apache-2.0 dual-licensed (builder's call).

## Approaches considered

| Approach | Trade-off | Verdict |
|---|---|---|
| **Rust + Tauri v2 multi-webview over system webviews (WebKit / WebView2 / WebKitGTK)** | Lowest RAM and battery, builds fast, works today. No Chrome Web Store extensions and no Widevine on WebKitGTK. | **Picked by the user.** |
| Rust + CEF (Chromium) | Matches the spec's Chromium pick and its DRM/extension story. Needs 1–2 GB of CEF plus several GB of builds on a nearly full disk, and is much slower to reach a working v0. | Later backend, behind the engine trait. |
| Rust kernel only, no shell | Safest foundation, but there is nothing to browse with. | Rejected. |

## Architecture (decided)

Cargo workspace, with the logic in pure-Rust crates that are tested without any UI:

- `crates/ara-kernel`: Profiles, Spaces, the tab tree (Favorites / Pinned folders / Today / Archive), split groups, sleep policy, and the tidy/archive rules. Events go out to a single consumer.
- `crates/ara-url`: omnibox input classification (URL vs search), clean-URL stripping, and site-search keywords.
- `crates/ara-command`: Command Bar sources and fuzzy ranking.
- `crates/ara-shield`: wraps `adblock` (adblock-rust). It produces WKContentRuleList JSON for macOS, a request matcher for WebView2, and cosmetic CSS, and keeps the per-site relax list.
- `crates/ara-rules`: Air Traffic Control. This is a pure matcher in v0; the UI comes later.
- `crates/ara-store`: local SQLite (rusqlite, bundled) holding state and session snapshots, with versioned migrations.
- `apps/desktop`: the Tauri v2 app. It owns windows and webviews and maps kernel state onto native child webviews.

Engine boundary: `apps/desktop` talks to webviews only through an `Engine` trait (create, navigate, set bounds, show/hide, destroy, eval, events). v0 implements it with Tauri/wry. A CEF implementation can be dropped in later.

UI: the browser chrome (sidebar, Command Bar, overlays) is SolidJS + TypeScript + Vite, using hand-written CSS design tokens and no UI framework. Each page tab is its own native child webview, positioned in the content rect. Overlays that must sit above page content (Command Bar, Peek frame) live in a transparent top-level overlay webview that is only created or shown while open.

Profile isolation: one WebKit data store per Profile (`data_store_identifier` on macOS 14+, `data_directory` elsewhere).

Performance: no hidden live previews and no preload. Sleeping a tab destroys its webview. A perf harness (startup time, RSS per tab count) is added early and tracked in the repo.

## Tab placement (user request)

The user picks where tabs live: **Left** (default), **Right**, **Top**, or **Bottom**. All four are first-class and switch live without a restart.

- **Left and Right** use the full sidebar (Favorites grid, Pinned, Today). Right mirrors Left, and the traffic lights stay top-left on macOS.
- **Top and Bottom** use a horizontal strip. Favorites become icon tiles at the start of the strip, followed by pinned tabs as compact icons, then Today tabs as chips. Folders become dropdown chips. On Bottom, the toolbar sits under the content, right above the tab strip.
- **Autohide/Focus** works in every placement: the strip or sidebar slides in from its own edge on hover or hotkey.

## Visual direction (user request: Dia + Aside)

> **Update (2026-12-01):** the user supplied an Aside reference design. The chrome moved to a neutral palette (#F5F5F5 backdrop, #090B0C text, #737373 muted), Geist, superellipse corners, inset Favorites tiles, muted inactive Today rows, and a new tab page with a floating search field and "Jump back in" cards. Aside's AI surfaces (Ask toggle, Chats, Agent tabs, model picker) were left out per the spec. The default search is Google.

Reference shots are in `docs/design/reference/`.

- **Window**: a tinted, translucent backdrop (vibrancy) fills the window. Page content sits on a raised, rounded card: about a 10px radius, a hairline border, a soft shadow, and an inset of about 6px from the window edges and the sidebar. The chrome is the backdrop, and the web page is the card.
- **Palette**: a warm off-white light theme (Dia cream, about `#F7F5F0` with a hint of the Space accent wash), and a deep, warm-neutral dark theme. Each Space tints the backdrop slightly (Aside's sky, Dia's sunlight).
- **Sidebar**: a 3-column Favorites grid of soft rounded tiles. Section labels are small, muted and sentence-case ("Pinned", "Today"). Rows are 13px system font with a 16px favicon and roomy line height. The selected row is a white pill with a subtle shadow, and there are no heavy highlights.
- **Toolbar**: inside the top of the content card, with back, forward and reload, then the URL shown as quiet text ("Search or type a URL"). The sidebar toggle sits next to the traffic lights.
- **Command Bar**: a centered floating card with a large input and grouped results, plus key hints (`Tab` to search a site).
- **Type**: the system UI font everywhere. A single serif display face (Instrument Serif, OFL) is used only for empty states and onboarding, the way Dia does it.
- **Motion**: short spring-like easing of 150–220ms. Nothing animates at idle.
- **Not adopted**: Dia's and Aside's AI-first surfaces (chat panes, "Ask anything" new tab). Ara's new tab is the Command Bar.

## Settled after builder check

- **Spaces ↔ Profiles** (from the spec): a Space is bound to exactly one Profile, and several Spaces may share it. A Space can also get a dedicated Profile. When a Space switch crosses into a different Profile, the active data store changes. The default install has one Space and one Profile.
- **Air Traffic Control** (from the spec, POWER): it is in the v0 kernel as a routing hook plus a matcher. A rule is a match (host glob, URL prefix or regex) mapped to an action (Space, optional Profile, and open-as tab, Peek or Little Window, in foreground or background). The rule list is empty by default. The UI is a simple list in Settings, added later in v0 if time allows.
- **Platform bar** (builder's call): CI runs `cargo test` for all crates and `cargo check` for the desktop app on macOS, Windows and Linux. v0 aims for feature-complete on macOS. On Windows and Linux the shell must compile and run. The blocker on Windows uses WebView2 request interception. On Linux, blocking is cosmetic plus navigation-level only until a WebKitGTK content filter is wired in, and that gap is tracked as a bug in the parity matrix.
- **Minimum macOS** (builder's call): 14 (Sonoma), because per-Profile data stores need it. Intel and Apple Silicon both run 14. Universal binary comes with release packaging.
- **Definitions** of Today/auto-archive, Peek, reset-to-home, Little Window and the others are in `docs/SPEC.md`.

## Left to the builder

Exact visual design within the spec's language, the crate API shapes, which filter lists to bundle versus fetch on first run, the default sleep timers, commit granularity, and when to ship which feature inside v0.
