<p align="center">
  <img src="apps/desktop/assets/logo.svg" width="96" alt="Ara" />
</p>

<h1 align="center">Ara</h1>

<p align="center"><b>A fast, calm, private browser.</b><br/>Arc's best ideas, none of the bloat, no forced AI, no forced account.</p>

<p align="center">
  <img src="docs/screenshots/empty-state.png" width="880" alt="Ara's new tab page" />
</p>

Ara is a web browser written in Rust. The default is simple and beautiful, and the depth is there when you want it.

> **Status: v0, moving fast.** It runs on macOS 14+ today. Windows and Linux build in CI.

## What works today

| | |
|---|---|
| **Tabs where you want them** | Left, right, top, or bottom (`⌃⌘1`–`4`), switched live. The sidebar can also auto-hide (`⌘S`), and Focus Mode (`⇧⌘F`) shows only the page. |
| **Favorites · Pinned · Today** | Favorites look like app icons. Pinned folders nest, can be renamed, and keep the pin when you close the tab. `−` resets a pinned tab to its home page. Today tabs auto-archive after 12 hours. |
| **Spaces & Profiles** | Spaces all live in one window. Switch with a two-finger swipe, the Space dots, or `⌥⌘←/→`. A Space can share a profile with others or keep its own logins in a fully isolated WebKit data store. |
| **Command Bar (`⌘T`)** | Opens URLs and searches Google (or your engine), and jumps to any open tab across Spaces or to archived tabs. Type a keyword then `⇥` to search one site (`g`, `yt`, `gh`, `w`, `maps`…). It also runs commands. It is never a chatbot. |
| **Peek** | Shift-click a link to preview it over the page. `Esc` closes it, and you can promote it to a tab or a Little Window. |
| **Little Window (`⌥⌘N`)** | A small window for quick lookups. Links opened from other apps land here, and you can promote one to a tab later. |
| **Split View** | Up to four panes (`⌃⇧=`). |
| **Shield** | Ad and tracker blocking uses Brave's adblock-rust engine with EasyList and EasyPrivacy. Network rules compile to WebKit content rules, and cosmetic filtering is CSS. Relaxing a site takes one click, and the element zapper (`⌥⌘Z`) hides anything you pick. |
| **Clean links (`⇧⌘C`)** | Copies the URL without `utm_*`, `fbclid`, `gclid`, `si` and similar tracking parameters, and unwraps Google and Facebook redirect links. |
| **Tab sleep** | Idle Today tabs release their webview. Pinned tabs, tabs playing audio and on-screen tabs are protected. |
| **Local-first** | No account, no telemetry, no Ara servers. State lives in a local SQLite file and restores on launch. |

<p align="center">
  <img src="docs/screenshots/command-bar.png" width="880" alt="Command Bar" />
</p>

<table>
  <tr>
    <td><img src="docs/screenshots/sidebar-light.png" alt="Sidebar on the left" /></td>
    <td><img src="docs/screenshots/top-tabs.png" alt="Tabs on top" /></td>
  </tr>
  <tr>
    <td><img src="docs/screenshots/dark-bottom.png" alt="Dark theme, tabs on the bottom" /></td>
    <td><img src="docs/screenshots/right-sage.png" alt="Dark theme, tabs on the right" /></td>
  </tr>
</table>

## Architecture

```
crates/
  ara-url       omnibox parsing, clean URLs, site search
  ara-kernel    Profiles, Spaces, Favorites/Pinned/Today, split, sleep, archive
  ara-rules     Air Traffic Control (URL routing rules)
  ara-command   Command Bar ranking (fuzzy, no AI)
  ara-shield    adblock-rust wrapper, WebKit rule compiler, zapper, relax
  ara-store     local SQLite persistence with corruption recovery
apps/desktop
  src-tauri     Rust shell: native page webviews, overlays, menu, platform code
  src           SolidJS chrome UI (~60 KB of JS)
```

All browser logic lives in pure-Rust crates that are tested headless. The shell maps that state onto **native system webviews**: WebKit on macOS, WebView2 on Windows and WebKitGTK on Linux. Every tab is its own webview inside the content card. Web pages get **no** access to Ara's IPC. They can only send three harmless messages (peek a link, open a link, zap an element).

The shell reaches pages only through an `Engine` trait, so a Chromium (CEF) backend can be added later for Chrome extensions and Widevine.

## Build & run

```sh
# Rust (rustup), Node 22+, pnpm
cargo test --workspace                  # 90+ tests
cd apps/desktop && pnpm install
pnpm tauri dev                          # run Ara
```

Two more ways to run it:

```sh
# End-to-end self-test of the real app (page load, Shield blocking, split, overlays, pins, Little Window)
cargo build -p ara-desktop --features custom-protocol
ARA_SELFTEST=1 ARA_DATA_DIR=$(mktemp -d) target/debug/ara

# Memory harness: 20 real sites, appends to perf/results.csv
scripts/perf.sh
```

The chrome UI also renders in a normal browser with demo data, which makes design work quick. Run `pnpm dev`, then open `http://localhost:1420/?placement=Top&theme=Dark`.

## Principles

The full product spec is in [`docs/SPEC.md`](docs/SPEC.md). In short:

1. Speed, memory and battery are release gates.
2. AI is never forced. It's off until you turn it on, and Off means gone.
3. An account is never forced. Everything works locally.
4. Private by default. No telemetry.
5. Every platform is first-class.

## License

Dual-licensed under MIT or Apache-2.0, at your option. The bundled filter lists are © their authors (EasyList, under GPLv3 or CC BY-SA 3.0). Geist is under the SIL Open Font License. Icons are from [Central Icons](https://centralicons.com) © iconists, used under the [Central Icons license](https://iconists.co/license). They are not covered by Ara's license and may not be reused as a standalone icon set. Maintainers with a license regenerate them with `scripts/icons/extract.mjs`.
