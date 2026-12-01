# Ara

**A fast, calm, private browser. Arc's best ideas, none of the bloat, no forced AI, no forced account.**

Ara is a general-purpose web browser written in Rust. It is meant for anyone: a parent, a tab-hoarding engineer, a designer, a privacy maximalist. The default is simple and beautiful. The depth is there when you want it.

> Status: **v0, under heavy construction.** macOS 14+ first. Windows and Linux build in CI.

## What it does

- **Tabs where you want them.** Left, right, top, or bottom, and you can switch live.
- **Favorites, Pinned, Today.** App-like favorites, nested pinned folders that never lose a pin, and a Today list that auto-archives overnight.
- **Spaces and Profiles in one window.** Work and Personal stay fully isolated, and a swipe switches between them.
- **Command Bar on ⌘T.** URLs, search, site search (`g ⇥ query`), and jumping to any open tab. It is never a chatbot.
- **Peek, Little Window, Split View.** Preview a link without leaving the page, open quick lookups in a small window, and tile up to four panes.
- **Built-in Shield.** Ad, tracker and cookie-banner blocking (adblock-rust), one-click site relax, and an element zapper.
- **Clean URL copy (⇧⌘C).** No more `utm_` junk in links you share.
- **Tab sleep.** Idle tabs release their memory, so speed and battery are features.
- **Local-first.** No account, no telemetry, and no Ara servers.

## Architecture

```
crates/
  ara-url       omnibox parsing, clean URLs, site search
  ara-kernel    Profiles, Spaces, Favorites/Pinned/Today, split, sleep, archive
  ara-rules     Air Traffic Control (URL routing rules)
  ara-command   Command Bar ranking
  ara-shield    content blocking (adblock-rust)
  ara-store     local SQLite persistence and session restore
apps/desktop    Tauri v2 shell (native webviews) + SolidJS chrome UI
```

All browser logic lives in pure-Rust crates that are tested headless. The desktop app only maps that state onto native webviews, through an `Engine` trait, so a Chromium (CEF) backend can be swapped in later.

## Build

```sh
# prerequisites: Rust (rustup), Node 22+, pnpm
cargo test --workspace
cd apps/desktop && pnpm install && pnpm tauri dev
```

## Principles

The product spec is in [`docs/SPEC.md`](docs/SPEC.md). In short:

1. Speed, memory and battery are release gates.
2. AI is never forced. It is off until you turn it on, and Off means gone.
3. An account is never forced. Everything works locally.
4. Private by default. No telemetry.
5. Every platform is first-class.

## License

Dual-licensed under MIT or Apache-2.0, at your option.
