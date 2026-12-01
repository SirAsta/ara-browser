# Ara — Product Spec (condensed)

This is a condensed version of the Master Build Prompt. **CORE** means the feature ships in the default experience. **POWER** means it ships, but stays off or hidden until the user opts in.

## North star

The last browser anyone has to switch from. It is stunning and native-feeling, as fast and calm as Safari, as compatible as Chrome, and as private as hardened Firefox. Arc's workflow is optional depth: a first-time user gets a piano, and a power user finds the saxophone in the bench.

## Principles (all CORE)

1. **Speed, memory and battery are release gates.** On a 20-tab workload, Ara must not use more than Chrome or Safari.
2. **Zero forced AI.** Nothing in the URL bar, and Cmd+T never opens a chatbot. AI stays off until the user turns it on, and Off removes every surface.
3. **Zero forced accounts.** Everything works locally. Sync is opt-in, and there is a local-only mode.
4. **Privacy by default.** No telemetry, and blocking is on. Fingerprint resistance, partitioned storage, no third-party cookies.
5. **Native UI.** Frameless, OS materials, system fonts, WCAG AA chrome.
6. **Cross-platform parity.** A feature that exists on only one OS is a bug.
7. **Piano default, saxophone depth.**
8. **Compatibility.** DRM, extensions, passkeys and SSO all work. This is a later backend for the system-webview build.
9. **Honesty.** One-click import, full export, and no sunset without a legacy path.

## Information architecture (CORE)

The sidebar has three zones per Space:

- **Favorites**: a grid of 4–12 always-on web apps that look like app icons. They never auto-archive.
- **Pinned**: a nested folder tree of tabs the user keeps. A pinned tab has a *home URL* and can be renamed independently of the page title. **Reset-to-home** (Arc used "−") sends it back to its home URL without unpinning it. Closing a pinned tab only unloads it, and the pin stays. A link opened from a pinned folder opens in a new Today tab and never replaces the folder's tab.
- **Today**: everything else lands here. **Auto-archive** moves Today tabs to the Archive after they go untouched for a configurable time (default 12h, or overnight at a chosen hour). The Archive is searchable and restorable. "Clear Today" keeps Favorites and Pinned.

A **Space** is a named workspace with its own Favorites, Pinned and Today, plus an accent color and icon. A **Profile** is an identity: cookies, storage, logins and extensions. Each Space binds to one Profile, and several Spaces may share one. Switching Spaces happens in the same window by click, shortcut, trackpad swipe, or horizontal mouse wheel. The default install has one Space and one Profile.

## Surfaces (CORE)

- **Command Bar** (Cmd/Ctrl+T): a floating palette with URL and search, site-search keywords (`g⇥ query`), fuzzy switching to tabs across Spaces, Favorites and Pinned, recently closed and Archive, browser commands, and extension commands. AI only shows here if it is enabled, and then as a secondary group.
- **Peek**: shift-click opens a link as a modal preview over the current page. Escape closes it. From there the user can promote it to a Today tab, pin it, send it to a Little Window or to another Space, or copy a clean URL.
- **Little Window** (⌥⌘N / Ctrl+Alt+N): a small floating window with minimal chrome, for quick lookups and for links opened from other apps. It can be promoted to a Today tab in any Space.
- **Split View**: drop one tab onto another, or onto an edge of the content area, to split. Up to 4 panes. Closing a pane returns its tab to the sidebar.
- **Focus Mode**: hides all chrome. Hover the edge or press a hotkey to reveal it.
- **Clean URL copy** (⇧⌘C): copies the URL without utm_*, fbclid, gclid, mc_eid and similar params, and unwraps known redirect wrappers.
- **Layout presets**: Sidebar (default), Horizontal top tabs, Compact/Autohide, Classic Plus. Every layout supports Split, Peek, Little Window and the Command Bar.

## Shield (CORE)

Built-in ad, tracker and cookie-banner blocking at MV2 grade. A per-site relax switch is one click away. An element zapper hides a chosen element on that domain permanently. Known tracking params are stripped on navigation. HTTPS-first.

## Tab sleep (CORE)

Idle Today tabs are discarded on a short timer and shown dimmed. Pinned tabs and tabs that are audible, playing video, on a WebRTC call, or have unsaved forms are protected. Battery Mode tightens the timers and reduces motion.

## POWER

- **Air Traffic Control**: URL rules that pick the Space, the Profile, and how the link opens (tab, Peek or Little Window).
- Boosts (per-site CSS/JS)
- Tidy
- Live Folders
- Download routing
- Tab trees
- Strict fingerprinting
- Temporary containers
- AI module: BYOK, off by default

## Anti-features (veto)

- Never hijack Cmd+T for a chatbot.
- Never require an account.
- Never turn telemetry on by default.
- Never ship a battery hog.
- Never let a platform lag behind.
- Never lose a pin.
- Never replace a folder tab.
- Never hide the site-relax switch.
- Never ship flaky drag-and-drop or blurry DPI.
- Never hold data hostage.
- Never silently change a default the user settled on.
