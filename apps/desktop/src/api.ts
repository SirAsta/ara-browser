import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { createStore, reconcile } from "solid-js/store";

export type Placement = "Left" | "Right" | "Top" | "Bottom";
export type Theme = "System" | "Light" | "Dark";

export interface UiTab {
  id: number;
  url: string;
  title: string;
  renamed: boolean;
  favicon: string | null;
  sleeping: boolean;
  audible: boolean;
  home_url: string | null;
}

export type UiNode =
  | ({ kind: "tab" } & UiTab)
  | { kind: "folder"; id: number; name: string; collapsed: boolean; children: UiNode[] };

export interface UiSpace {
  id: number;
  name: string;
  icon: string;
  accent: string;
  profile: number;
  favorites: UiTab[];
  pinned: UiNode[];
  today: UiTab[];
  active: number | null;
}

export interface Settings {
  placement: Placement;
  autohide: boolean;
  compact: boolean;
  theme: Theme;
  archive_after_ms: number;
  sleep_after_ms: number;
  search_template: string;
  reduce_motion: boolean;
  preload: boolean;
  ai_enabled: boolean;
  ai_provider: string;
}

export interface UiState {
  profiles: { id: number; name: string }[];
  spaces: UiSpace[];
  active_space: number;
  active_tab: number | null;
  visible: number[];
  archive: { index: number; title: string; url: string; favicon: string | null; archived_ms: number }[];
  settings: Settings;
}

export type Overlay =
  | { kind: "none" }
  | { kind: "command"; prefill: string; replace: boolean }
  | { kind: "peek"; url: string };

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

export const NEW_TAB_URL = "ara://newtab";
export const SETTINGS_URL = "ara://settings";

export interface LoadTiming {
  tab: number;
  paint_ms: number;
  instant: boolean;
  total_ms: number;
  ttfb_ms: number;
  dcl_ms: number;
  load_ms: number;
}

export interface Pr {
  title: string;
  url: string;
  repo: string;
  number: number;
  author: string;
  draft: boolean;
  updated: string;
}

export interface Payload {
  github?: { connected: boolean; error: string | null; prs: Pr[] };
  load?: LoadTiming | null;
  state: UiState;
  overlay: Overlay;
  focus_mode: boolean;
  shield: { host: string | null; relaxed: boolean };
  viewport: Rect;
}

export type CmdItem =
  | { kind: "navigate"; url: string }
  | { kind: "search"; q: string; url: string }
  | { kind: "siteSearch"; keyword: string; name: string; q: string; url: string }
  | { kind: "switchTab"; id: number; title: string; url: string; space: string }
  | { kind: "openArchived"; index: number; title: string; url: string }
  | { kind: "history"; title: string; url: string }
  | { kind: "command"; id: string; title: string; shortcut: string | null };

export type Zone = { zone: "favorites" } | { zone: "pinned"; folder: number | null } | { zone: "today" };

const empty: Payload = {
  state: {
    profiles: [],
    spaces: [],
    active_space: 0,
    active_tab: null,
    visible: [],
    archive: [],
    settings: {
      placement: "Left",
      autohide: false,
      compact: false,
      theme: "System",
      archive_after_ms: 0,
      sleep_after_ms: 0,
      search_template: "",
      reduce_motion: false,
      preload: true,
      ai_enabled: false,
      ai_provider: "anthropic",
    },
  },
  overlay: { kind: "none" },
  focus_mode: false,
  shield: { host: null, relaxed: false },
  viewport: { x: 0, y: 0, w: 0, h: 0 },
};

const [store, setStore] = createStore<Payload>(empty);
export { store };

/** True when running inside Ara; false when previewing the chrome in a browser. */
export const native = "__TAURI_INTERNALS__" in window;

function invoke<T = unknown>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (native) return tauriInvoke<T>(cmd, args);
  if (cmd === "activate") setStore("state", "active_tab", args!.tab as number);
  if (cmd === "switch_space") setStore("state", "active_space", args!.space as number);
  if (cmd === "set_settings") setStore("state", "settings", args!.patch as object);
  if (cmd === "thumbnails") return Promise.resolve({} as T);
  if (cmd === "cmd_query")
    return Promise.resolve([
      { kind: "search", q: "rust async book", url: "" },
      { kind: "siteSearch", keyword: "yt", name: "YouTube", q: "rust async book", url: "" },
      { kind: "switchTab", id: 101, title: "The Rust Programming Language", url: "https://doc.rust-lang.org/book/", space: "Personal" },
      { kind: "switchTab", id: 102, title: "Asynchronous Programming in Rust", url: "https://rust-lang.github.io/async-book/", space: "Work" },
      { kind: "command", id: "split", title: "Split view with next tab", shortcut: "⌃⇧=" },
      { kind: "openArchived", index: 0, title: "Tokio tutorial", url: "https://tokio.rs/tokio/tutorial" },
    ] as T);
  return Promise.resolve(undefined as T);
}

export async function connect() {
  if (!native) {
    const { demoPayload } = await import("./demo");
    setStore(demoPayload());
    return;
  }
  await listen<Payload>("ara-state", (e) => setStore(reconcile(e.payload, { key: "id", merge: true })));
  const first = await invoke<Payload>("state");
  if (first && (first as Payload).state) setStore(reconcile(first, { key: "id", merge: true }));
}

export const activeSpace = () => store.state.spaces.find((s) => s.id === store.state.active_space);

export function findTab(id: number | null): UiTab | undefined {
  if (id == null) return undefined;
  for (const sp of store.state.spaces) {
    const hit =
      sp.favorites.find((t) => t.id === id) ??
      sp.today.find((t) => t.id === id) ??
      findInNodes(sp.pinned, id);
    if (hit) return hit;
  }
  return undefined;
}

function findInNodes(nodes: UiNode[], id: number): UiTab | undefined {
  for (const n of nodes) {
    if (n.kind === "tab" && n.id === id) return n;
    if (n.kind === "folder") {
      const hit = findInNodes(n.children, id);
      if (hit) return hit;
    }
  }
  return undefined;
}

export const api = {
  setViewport: (rect: Rect, window: Rect) => invoke("set_viewport", { rect, window }),
  query: (q: string) => invoke<CmdItem[]>("cmd_query", { q }),
  run: (item: CmdItem, replace: boolean) => invoke("cmd_run", { item, replace }),
  openInput: (text: string, replace: boolean) => invoke("open_input", { text, replace }),
  closeOverlay: () => invoke("close_overlay"),
  newTab: () => invoke("new_tab"),
  openSettings: () => invoke("open_settings"),
  githubConnect: (token?: string) => invoke("github_connect", { token: token ?? null }),
  githubDisconnect: () => invoke("github_disconnect"),
  githubRefresh: () => invoke("github_refresh"),
  openUrl: (url: string) => invoke("cmd_run", { item: { kind: "navigate", url }, replace: false }),
  passwords: () => invoke<{ origin: string; username: string; updated_ms: number }[]>("passwords"),
  deletePassword: (origin: string, username: string) => invoke("delete_password", { origin, username }),
  relaxedSites: () => invoke<string[]>("relaxed_sites"),
  unrelaxSite: (host: string) => invoke("unrelax_site", { host }),
  clearHistory: () => invoke("clear_history"),
  setAiKey: (provider: string, key: string) => invoke("set_ai_key", { provider, key }),
  hasAiKey: (provider: string) => invoke<boolean>("has_ai_key", { provider }),
  importBrowser: (browser: string) => invoke("import_browser", { browser }),
  saveLogin: (save: boolean) => invoke("save_login", { save }),
  prerender: (input: string) => invoke("prerender", { input }),
  cancelPrerender: () => invoke("cancel_prerender"),
  warm: (tab: number) => invoke("warm", { tab }),
  trafficLights: (visible: boolean) => invoke("traffic_lights", { visible }),
  thumbnails: (urls: string[]) => invoke<Record<string, string>>("thumbnails", { urls }),
  commandBar: (replace = false) => invoke("open_command_bar", { replace }),
  activate: (tab: number) => invoke("activate", { tab }),
  close: (tab: number) => invoke("close_tab", { tab }),
  reset: (tab: number) => invoke("reset_tab", { tab }),
  rename: (tab: number, name: string | null) => invoke("rename_tab", { tab, name }),
  moveTab: (tab: number, to: Zone, index?: number) => invoke("move_tab", { tab, to, index }),
  moveFolder: (folder: number, parent: number | null, index?: number) =>
    invoke("move_folder", { folder, parent, index }),
  moveToSpace: (tab: number, space: number) => invoke("move_tab_to_space", { tab, space }),
  createFolder: (parent: number | null, name: string) => invoke<number>("create_folder", { parent, name }),
  renameFolder: (folder: number, name: string) => invoke("rename_folder", { folder, name }),
  deleteFolder: (folder: number) => invoke("delete_folder", { folder }),
  toggleFolder: (folder: number, collapsed: boolean) => invoke("toggle_folder", { folder, collapsed }),
  switchSpace: (space: number) => invoke("switch_space", { space }),
  stepSpace: (delta: number) => invoke("step_space", { delta }),
  addSpace: (name: string, ownProfile: boolean) => invoke<number>("add_space", { name, ownProfile }),
  updateSpace: (space: number, patch: { name?: string; icon?: string; accent?: string }) =>
    invoke("update_space", { space, ...patch }),
  removeSpace: (space: number) => invoke("remove_space", { space }),
  nav: (action: "back" | "forward" | "reload") => invoke("nav", { action }),
  settings: (patch: Partial<Settings>) => invoke("set_settings", { patch }),
  focusMode: (on: boolean) => invoke("set_focus_mode", { on }),
  splitWith: (tab: number) => invoke("split_with", { tab }),
  unsplit: (tab: number) => invoke("unsplit", { tab }),
  restoreArchived: (index: number) => invoke("restore_archived", { index }),
  clearToday: () => invoke("clear_today"),
  peekPromote: () => invoke("peek_promote"),
  peekToLittle: () => invoke("peek_to_little"),
  shieldRelax: () => invoke("shield_relax"),
  shieldZap: () => invoke("shield_zap"),
  littleOpen: (url?: string) => invoke("little_open", { url }),
  littleNavigate: (label: string, text: string) => invoke("little_navigate", { label, text }),
  littlePromote: (label: string) => invoke("little_promote", { label }),
  littleNav: (label: string, delta: number) => invoke("little_nav", { label, delta }),
};

export function hostOf(url: string): string {
  try {
    return new URL(url).hostname.replace(/^www\./, "");
  } catch {
    return url;
  }
}

/// A short, human label for a URL: host plus a hint of the path.
export function prettyUrl(url: string): string {
  try {
    const u = new URL(url);
    if (!/^https?:$/.test(u.protocol)) return url;
    const path = u.pathname === "/" ? "" : decodeURIComponent(u.pathname);
    return u.hostname.replace(/^www\./, "") + path;
  } catch {
    return url;
  }
}

/** "Search Google or type a URL", named after the user's search engine. */
export function searchPlaceholder() {
  const t = store.state.settings.search_template;
  const known: Record<string, string> = {
    google: "Google",
    duckduckgo: "DuckDuckGo",
    bing: "Bing",
    brave: "Brave",
    kagi: "Kagi",
    ecosia: "Ecosia",
    perplexity: "Perplexity",
  };
  const host = (() => {
    try {
      return new URL(t.replace("{q}", "")).hostname;
    } catch {
      return "";
    }
  })();
  const name = Object.entries(known).find(([k]) => host.includes(k))?.[1];
  return name ? `Search ${name} or type a URL` : "Search or type a URL";
}


let prerenderTimer: number | undefined;
/** Pre-loads the top result after a short pause in typing, so Enter is instant. */
export function prerenderSoon(items: CmdItem[]) {
  clearTimeout(prerenderTimer);
  const top = items[0];
  if (!top || !("url" in top) || !/^https?:/.test(top.url)) return;
  if (top.kind !== "navigate" && top.kind !== "search" && top.kind !== "siteSearch") return;
  // Follows each keystroke (coalescing very fast typing); the hidden page is
  // reused, so each step is just a navigation on a warm connection.
  prerenderTimer = window.setTimeout(() => api.prerender(top.url), 40);
}

const PR_RE = /^https:\/\/github\.com\/([^/]+)\/([^/]+)\/pull\/(\d+)/;

/** "owner/repo" and number when `url` is a GitHub pull request. */
export function prOf(url: string): { repo: string; number: number } | null {
  const m = PR_RE.exec(url);
  return m ? { repo: `${m[1]}/${m[2]}`, number: Number(m[3]) } : null;
}

/** A tab's label: its title, or a tidy host name instead of a raw URL. */
export function niceTitle(t: { title: string; url: string }): string {
  if (t.title && t.title !== t.url) return t.title;
  const pr = prOf(t.url);
  if (pr) return `${pr.repo} #${pr.number}`;
  try {
    const u = new URL(t.url);
    if (!/^https?:$/.test(u.protocol)) return t.url;
    const host = u.hostname.replace(/^www\./, "");
    const first = u.pathname.split("/").filter(Boolean)[0];
    return first && first.length < 24 ? `${host}/${first}` : host;
  } catch {
    return t.url;
  }
}
