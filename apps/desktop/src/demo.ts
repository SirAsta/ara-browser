import type { Payload, UiTab } from "./api";

/** Sample state for previewing the chrome in a plain browser (no Tauri). */
let id = 100;
const tab = (url: string, title: string, extra: Partial<UiTab> = {}): UiTab => ({
  id: ++id,
  url,
  title,
  renamed: false,
  favicon: `https://${new URL(url).hostname}/favicon.ico`,
  sleeping: false,
  audible: false,
  home_url: null,
  ...extra,
});

export function demoPayload(): Payload {
  const q = new URLSearchParams(location.search);
  const fav = [
    tab("https://mail.google.com/", "Inbox", { home_url: "https://mail.google.com/" }),
    tab("https://calendar.google.com/", "Calendar", { home_url: "https://calendar.google.com/" }),
    tab("https://www.figma.com/", "Figma", { home_url: "https://www.figma.com/", sleeping: true }),
    tab("https://github.com/", "GitHub", { home_url: "https://github.com/" }),
    tab("https://www.notion.so/", "Notion", { home_url: "https://www.notion.so/" }),
    tab("https://slack.com/", "Slack", { home_url: "https://slack.com/", sleeping: true }),
  ];
  const active = q.get("page") === "settings"
    ? tab("ara://settings", "Settings")
    : tab("https://doc.rust-lang.org/book/", "The Rust Programming Language");
  const today = [
    active,
    tab("https://news.ycombinator.com/", "Hacker News"),
    tab("https://www.youtube.com/watch?v=jfKfPfyJRdk", "lofi hip hop radio", { audible: true }),
    tab("https://tauri.app/", "Tauri 2.0"),
    tab("https://en.wikipedia.org/wiki/Arc", "Arc - Wikipedia", { sleeping: true }),
  ];
  return {
    state: {
      profiles: [{ id: 1, name: "Personal" }],
      spaces: [
        {
          id: 2,
          name: "Personal",
          icon: "",
          accent: q.get("accent") ?? "#5B8DEF",
          profile: 1,
          favorites: fav,
          pinned: [
            {
              kind: "folder",
              id: 50,
              name: "Ara launch",
              collapsed: false,
              children: [
                { kind: "tab", ...tab("https://linear.app/", "Roadmap", { home_url: "https://linear.app/", renamed: true }) },
                { kind: "tab", ...tab("https://www.notion.so/spec", "Product spec", { home_url: "https://www.notion.so/spec" }) },
              ],
            },
            { kind: "tab", ...tab("https://www.are.na/", "Moodboard", { home_url: "https://www.are.na/", sleeping: true }) },
          ],
          today,
          active: active.id,
        },
        { id: 3, name: "Work", icon: "", accent: "#6FA8DC", profile: 1, favorites: [], pinned: [], today: [], active: null },
        { id: 4, name: "Side", icon: "", accent: "#8BC48A", profile: 1, favorites: [], pinned: [], today: [], active: null },
      ],
      active_space: 2,
      active_tab: q.get("empty") ? null : active.id,
      visible: [active.id],
      archive: [
        { index: 0, title: "Designing a calmer browser", url: "https://www.figma.com/community", favicon: "https://www.figma.com/favicon.ico", archived_ms: Date.now() - 42 * 60000 },
        { index: 1, title: "Tokio tutorial: Spawning", url: "https://tokio.rs/tokio/tutorial/spawning", favicon: "https://tokio.rs/favicon.ico", archived_ms: Date.now() - 3 * 3600000 },
        { index: 2, title: "Golden Gate Park - Wikipedia", url: "https://en.wikipedia.org/wiki/Golden_Gate_Park", favicon: "https://en.wikipedia.org/favicon.ico", archived_ms: Date.now() - 26 * 3600000 },
      ],
      settings: {
        placement: (q.get("placement") as any) ?? "Left",
        autohide: q.get("autohide") === "1",
        compact: false,
        theme: (q.get("theme") as any) ?? "Light",
        archive_after_ms: 0,
        sleep_after_ms: 0,
        search_template: "https://www.google.com/search?q={q}",
        reduce_motion: false,
        preload: true,
        ai_enabled: false,
        ai_provider: "anthropic",
      },
    },
    overlay: q.get("overlay") === "command" ? { kind: "command", prefill: "", replace: false } : { kind: "none" },
    focus_mode: false,
    shield: { host: "doc.rust-lang.org", relaxed: false },
    viewport: { x: 0, y: 0, w: 0, h: 0 },
  };
}
