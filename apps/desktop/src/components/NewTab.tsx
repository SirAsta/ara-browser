import { listen } from "@tauri-apps/api/event";
import { Menu, MenuItem } from "@tauri-apps/api/menu";
import { createResource, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { activeSpace, api, hostOf, native, prerenderSoon, prettyUrl, searchPlaceholder, store, type CmdItem } from "../api";
import { Favicon } from "./Favicon";
import { Icon } from "./Icon";
import { Mark } from "./Mark";

const ENGINES: [string, string][] = [
  ["Google", "https://www.google.com/search?q={q}"],
  ["DuckDuckGo", "https://duckduckgo.com/?q={q}"],
  ["Bing", "https://www.bing.com/search?q={q}"],
  ["Brave", "https://search.brave.com/search?q={q}"],
  ["Kagi", "https://kagi.com/search?q={q}"],
  ["Ecosia", "https://www.ecosia.org/search?q={q}"],
];

function engineName() {
  const t = store.state.settings.search_template;
  return ENGINES.find(([, u]) => u === t)?.[0] ?? "Search";
}

function ago(ms: number) {
  const m = Math.round((Date.now() - ms) / 60000);
  if (m < 1) return "just now";
  if (m < 60) return `${m} min ago`;
  const h = Math.round(m / 60);
  if (h < 24) return h === 1 ? "an hour ago" : `${h} hours ago`;
  const d = Math.round(h / 24);
  return d === 1 ? "yesterday" : `${d} days ago`;
}

async function popup(items: [string, () => void, boolean?][]) {
  if (!native) return;
  const menu = await Menu.new({
    items: await Promise.all(
      items.map(([text, action, checked]) => MenuItem.new({ text: checked ? `✓  ${text}` : `     ${text}`, action })),
    ),
  });
  await menu.popup();
}

function label(it: CmdItem): string {
  switch (it.kind) {
    case "navigate":
      return prettyUrl(it.url);
    case "search":
    case "siteSearch":
      return it.q;
    default:
      return it.title;
  }
}

function meta(it: CmdItem): string {
  switch (it.kind) {
    case "navigate":
      return "Open";
    case "search":
      return `Search ${engineName()}`;
    case "siteSearch":
      return `Search ${it.name}`;
    case "switchTab":
      return "Switch to tab";
    case "openArchived":
      return "Recent";
    case "history":
      return hostOf(it.url);
    default:
      return it.shortcut ?? "";
  }
}

/** The New Tab page: search, quick controls, and recent pages. */
export function NewTab() {
  let input!: HTMLInputElement;
  const [scope, setScope] = createSignal<"web" | "tabs">("web");
  const [items, setItems] = createSignal<CmdItem[]>([]);
  const [sel, setSel] = createSignal(0);
  const recent = () => store.state.archive.slice(0, 3);
  const [thumbs] = createResource(
    () => recent().map((a) => a.url).join("\n"),
    async (key): Promise<Record<string, string>> => (key ? api.thumbnails(key.split("\n")) : {}),
  );

  const query = async () => {
    const q = input.value;
    if (!q.trim()) return setItems([]);
    let res = await api.query(q);
    if (scope() === "tabs") res = res.filter((r) => r.kind === "switchTab" || r.kind === "openArchived");
    setItems(res.slice(0, 7));
    setSel(0);
    if (scope() === "web") prerenderSoon(res);
  };

  const run = () => {
    const it = items()[sel()];
    if (it) api.run(it, true);
    else if (input.value.trim()) api.openInput(input.value, true);
    input.value = "";
    setItems([]);
  };

  onMount(() => {
    input.focus();
    if (!native) return;
    const un = listen("ara-ntp-focus", () => input.focus());
    onCleanup(() => un.then((f) => f()));
  });

  const space = activeSpace;

  return (
    <div class="ntp">
      <div class="ntp-inner">
        <Mark class="ntp-logo" />
        <div class="ntp-search-wrap">
          <label class="ntp-search">
            <input
              ref={input}
              spellcheck={false}
              autocomplete="off"
              placeholder={scope() === "tabs" ? "Search your tabs" : searchPlaceholder()}
              onInput={query}
              onKeyDown={(e) => {
                const n = items().length;
                if (e.key === "Enter") {
                  e.preventDefault();
                  run();
                } else if (e.key === "ArrowDown" && n) {
                  e.preventDefault();
                  setSel((s) => (s + 1) % n);
                } else if (e.key === "ArrowUp" && n) {
                  e.preventDefault();
                  setSel((s) => (s - 1 + n) % n);
                } else if (e.key === "Tab") {
                  e.preventDefault();
                  setScope((s) => (s === "web" ? "tabs" : "web"));
                  query();
                } else if (e.key === "Escape") {
                  input.value = "";
                  setItems([]);
                  api.cancelPrerender();
                }
              }}
            />
            <span class="ntp-hint">
              <span class="kbd">Tab</span> to switch
            </span>
            <span class="segmented">
              <button class={scope() === "web" ? "on" : ""} onClick={() => (setScope("web"), query(), input.focus())}>
                Web
              </button>
              <button class={scope() === "tabs" ? "on" : ""} onClick={() => (setScope("tabs"), query(), input.focus())}>
                Tabs
              </button>
            </span>
          </label>
          <Show when={items().length}>
            <div class="ntp-results">
              <For each={items()}>
                {(it, i) => (
                  <div
                    class={`result ${i() === sel() ? "sel" : ""}`}
                    onMouseMove={() => setSel(i())}
                    onMouseDown={(e) => {
                      e.preventDefault();
                      setSel(i());
                      run();
                    }}
                  >
                    <Icon
                      name={
                        it.kind === "switchTab" ? "tabs" : it.kind === "navigate" ? "globe" : it.kind === "command" ? "command" : it.kind === "openArchived" || it.kind === "history" ? "clock" : "search"
                      }
                    />
                    <span class="label">{label(it)}</span>
                    <span class="meta">{meta(it)}</span>
                  </div>
                )}
              </For>
            </div>
          </Show>
          <div class="ntp-chips">
            <button class="chip-btn icon-only" title="Command Bar (⌘L)" onClick={() => api.commandBar(false)}>
              <Icon name="plusSmall" />
            </button>
            <button
              class="chip-btn"
              onClick={() =>
                popup(store.state.spaces.map((sp) => [sp.name, () => api.switchSpace(sp.id), sp.id === store.state.active_space]))
              }
            >
              <Icon name="tabs" />
              {space()?.name ?? "Space"}
              <Icon name="chevronDown" class="caret" />
            </button>
            <button
              class="chip-btn"
              onClick={() =>
                popup([
                  ["Block ads and trackers", () => store.shield.relaxed && api.shieldRelax(), !store.shield.relaxed],
                  ["Allow on this site", () => !store.shield.relaxed && api.shieldRelax(), store.shield.relaxed],
                ])
              }
            >
              <Icon name="shield" />
              Shield
              <Icon name="chevronDown" class="caret" />
            </button>
            <span class="grow" />
            <button
              class="chip-btn"
              onClick={() =>
                popup(
                  ENGINES.map(([name, url]) => [
                    name,
                    () => api.settings({ search_template: url }),
                    url === store.state.settings.search_template,
                  ]),
                )
              }
            >
              <Icon name="globe" />
              {engineName()}
              <Icon name="chevronDown" class="caret" />
            </button>
          </div>
        </div>
        <Show when={recent().length}>
          <section class="ntp-recent">
            <h3>Recent</h3>
            <div class="ntp-cards">
              <For each={recent()}>
                {(a) => (
                  <button class="ntp-card" onClick={() => api.restoreArchived(a.index)} title={a.url}>
                    <span class="meta">
                      <Favicon url={a.url} src={a.favicon} />
                      <span>{ago(a.archived_ms)}</span>
                    </span>
                    <span class="title">{a.title}</span>
                    <span class="desc">{prettyUrl(a.url)}</span>
                    <span class="shot">
                      <Show when={thumbs()?.[a.url]} fallback={<span class="shot-empty">{hostOf(a.url)}</span>}>
                        <img src={thumbs()![a.url]} alt="" draggable={false} />
                      </Show>
                    </span>
                  </button>
                )}
              </For>
            </div>
          </section>
        </Show>
      </div>
    </div>
  );
}
