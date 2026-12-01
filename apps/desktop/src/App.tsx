import { listen } from "@tauri-apps/api/event";
import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { activeSpace, api, findTab, hostOf, native, NEW_TAB_URL, searchPlaceholder, SETTINGS_URL, store, type UiNode, type UiTab } from "./api";
import { endDrag, startDrag } from "./dnd";
import { Favicon } from "./components/Favicon";
import { Icon } from "./components/Icon";
import { tabMenu } from "./components/menus";
import { Favorites, Sidebar } from "./components/Sidebar";
import { useTheme } from "./theme";
import { NewTab } from "./components/NewTab";
import { SettingsPage } from "./components/Settings";

function Toolbar(props: { needsTraffic: boolean; collapsed: boolean }) {
  const tab = () => findTab(store.state.active_tab);
  const isNtp = () => !tab() || tab()!.url.startsWith("ara://");
  const url = () => tab()?.url ?? "";
  const parts = createMemo(() => {
    try {
      const u = new URL(url());
      if (!/^https?:$/.test(u.protocol)) return { host: url(), path: "" };
      const path = (u.pathname === "/" ? "" : decodeURIComponent(u.pathname)) + (u.search ? "?…" : "");
      return { host: u.hostname.replace(/^www\./, ""), path };
    } catch {
      return { host: url(), path: "" };
    }
  });
  const load = () => (store.load && store.load.tab === store.state.active_tab ? store.load : null);

  return (
    <div class={`toolbar ${props.needsTraffic ? "needs-traffic" : ""}`} data-tauri-drag-region="deep">
      <button
        class="tool"
        title={props.collapsed ? "Show sidebar (⌘S)" : "Hide sidebar (⌘S)"}
        onClick={() => api.settings({ autohide: !props.collapsed })}
      >
        <Icon name={props.collapsed ? "sidebarHidden" : "sidebar"} />
      </button>
      <button class="tool" title="Back (⌘[)" onClick={() => api.nav("back")}>
        <Icon name="back" />
      </button>
      <button class="tool" title="Forward (⌘])" onClick={() => api.nav("forward")}>
        <Icon name="forward" />
      </button>
      <button class="tool small" title="Reload (⌘R)" onClick={() => api.nav("reload")}>
        <Icon name="reload" />
      </button>
      <button class="address" onClick={() => api.commandBar(!isNtp())} title={url()}>
        <Icon name="search" />
        <span class="bar" />
        <Show when={!isNtp()} fallback={<span class="placeholder">{searchPlaceholder()}</span>}>
          <span class="host">{parts().host}</span>
          <span class="path">{parts().path}</span>
        </Show>
      </button>
      <Show when={load()}>
        <span
          class={`load-time ${load()!.instant ? "instant" : ""}`}
          title={
            load()!.instant
              ? "Pre-loaded while you typed — on screen the moment you pressed Enter"
              : `On screen in ${load()!.paint_ms || load()!.total_ms} ms (first paint)\nServer response ${load()!.ttfb_ms} ms · Content ready ${load()!.dcl_ms} ms · Fully loaded ${load()!.load_ms} ms`
          }
        >
          <Icon name="bolt" />
          {(() => {
            const ms = load()!.paint_ms || load()!.total_ms;
            return load()!.instant ? "Instant" : ms < 1000 ? `${ms} ms` : `${(ms / 1000).toFixed(2)} s`;
          })()}
        </span>
      </Show>
      <Show when={store.shield.host && !isNtp()}>
        <button
          class={`tool ${store.shield.relaxed ? "" : "on"}`}
          title={
            store.shield.relaxed
              ? `Shield is off for ${store.shield.host}. Click to block ads and trackers again.`
              : `Shield is blocking ads and trackers. Click to allow them on ${store.shield.host}.`
          }
          onClick={() => api.shieldRelax()}
        >
          <Icon name={store.shield.relaxed ? "shieldOff" : "shield"} />
        </button>
      </Show>
    </div>
  );
}

function flattenPinned(nodes: UiNode[], out: UiTab[] = []): UiTab[] {
  for (const n of nodes) {
    if (n.kind === "tab") out.push(n);
    else flattenPinned(n.children, out);
  }
  return out;
}

function Strip() {
  const space = activeSpace;
  const pinned = () => flattenPinned(space()?.pinned ?? []);
  let wheel = 0;
  return (
    <div
      class="strip"
      data-tauri-drag-region
      onWheel={(e) => {
        if (e.deltaX !== 0 && Math.abs(e.deltaX) > Math.abs(e.deltaY)) return;
        wheel += e.deltaY;
        const tabs = (e.currentTarget as HTMLElement).querySelector(".tabs");
        if (tabs) tabs.scrollLeft += e.deltaY;
      }}
    >
      <Favorites compact />
      <Show when={pinned().length && (space()?.favorites.length ?? 0)}>
        <span class="sep" />
      </Show>
      <For each={pinned()}>
        {(t) => (
          <button
            class={`chip pinned ${store.state.active_tab === t.id ? "active" : ""} ${t.sleeping ? "sleeping" : ""}`}
            title={t.title}
            onClick={() => api.activate(t.id)}
            onContextMenu={(e) => {
              e.preventDefault();
              tabMenu(t, "pinned", () => {});
            }}
          >
            <Favicon url={t.url} src={t.favicon} />
          </button>
        )}
      </For>
      <Show when={pinned().length || (space()?.favorites.length ?? 0)}>
        <span class="sep" />
      </Show>
      <div class="tabs" data-tauri-drag-region>
        <For each={space()?.today ?? []}>
          {(t) => (
            <div
              class={`chip ${store.state.active_tab === t.id ? "active" : ""} ${t.sleeping ? "sleeping" : ""}`}
              title={t.url}
              draggable={true}
              onDragStart={(e) => startDrag(e, { kind: "tab", id: t.id })}
              onDragEnd={endDrag}
              onMouseDown={(e) => e.button === 0 && api.activate(t.id)}
              onAuxClick={(e) => e.button === 1 && api.close(t.id)}
              onContextMenu={(e) => {
                e.preventDefault();
                tabMenu(t, "today", () => {});
              }}
            >
              <Favicon url={t.url} src={t.favicon} />
              <span class="title">{t.title || hostOf(t.url)}</span>
              <button
                class="x"
                onClick={(e) => {
                  e.stopPropagation();
                  api.close(t.id);
                }}
              >
                <Icon name="x" />
              </button>
            </div>
          )}
        </For>
        <button class="tool" title="New Tab (⌘T)" onClick={() => api.newTab()}>
          <Icon name="plus" />
        </button>
      </div>
      <For each={store.state.spaces.length > 1 ? store.state.spaces : []}>
        {(sp) => (
          <button
            class={`space-dot ${sp.id === store.state.active_space ? "active" : ""}`}
            style={{ "--space-accent": sp.accent }}
            title={sp.name}
            onClick={() => api.switchSpace(sp.id)}
          >
            <span class="pip" />
          </button>
        )}
      </For>
    </div>
  );
}

function NewSpace(props: { onClose: () => void }) {
  let input!: HTMLInputElement;
  const [own, setOwn] = createSignal(false);
  onMount(() => input.focus());
  const create = async () => {
    const name = input.value.trim();
    if (!name) return;
    await api.addSpace(name, own());
    props.onClose();
  };
  return (
    <div class="dialog-scrim" onClick={props.onClose}>
      <div class="dialog" onClick={(e) => e.stopPropagation()}>
        <h2>New Space</h2>
        <input
          ref={input}
          type="text"
          placeholder="Work, Personal, Side project…"
          onKeyDown={(e) => {
            if (e.key === "Enter") create();
            if (e.key === "Escape") props.onClose();
          }}
        />
        <label>
          <input type="checkbox" checked={own()} onChange={(e) => setOwn(e.currentTarget.checked)} />
          Separate logins (its own profile)
        </label>
        <div class="buttons">
          <button class="btn" onClick={props.onClose}>
            Cancel
          </button>
          <button class="btn primary" onClick={create}>
            Create
          </button>
        </div>
      </div>
    </div>
  );
}

export default function App() {
  useTheme();
  const showNtp = () => {
    const t = findTab(store.state.active_tab);
    return !t || t.url === NEW_TAB_URL;
  };
  const settings = () => store.state.settings;
  const placement = () => settings().placement;
  const vertical = () => placement() === "Left" || placement() === "Right";
  const [peekOpen, setPeekOpen] = createSignal(false);
  const collapsed = () => settings().autohide && !peekOpen();
  const [newSpace, setNewSpace] = createSignal(false);
  const [toast, setToast] = createSignal<string | null>(null);
  const [savePrompt, setSavePrompt] = createSignal<{ origin: string; username: string; update: boolean } | null>(null);
  // Window buttons hide with the sidebar, like the rest of the chrome.
  const lightsVisible = () => !store.focus_mode && !collapsed();
  const needsTraffic = () => lightsVisible() && (placement() === "Right" || placement() === "Bottom");

  let viewport!: HTMLDivElement;
  let raf = 0;
  let last = "";
  const measureNow = () => {
    if (!viewport) return;
    const r = viewport.getBoundingClientRect();
    const rect = { x: Math.round(r.left), y: Math.round(r.top), w: Math.round(r.width), h: Math.round(r.height) };
    const key = `${rect.x},${rect.y},${rect.w},${rect.h},${window.innerWidth},${window.innerHeight}`;
    if (key === last) return;
    last = key;
    api.setViewport(rect, { x: 0, y: 0, w: window.innerWidth, h: window.innerHeight });
  };
  const measure = () => {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(measureNow);
  };

  onMount(() => {
    const ro = new ResizeObserver(measure);
    ro.observe(viewport);
    window.addEventListener("resize", measure);
    measure();
    if (!native) return;
    const unlisten = [
      listen<string>("ara-toast", (e) => {
        setToast(e.payload);
        setTimeout(() => setToast(null), 1600);
      }),
      listen("ara-new-space", () => setNewSpace(true)),
      listen<{ origin: string; username: string; update: boolean }>("ara-save-login", (e) => setSavePrompt(e.payload)),
      listen<{ browser: string; passwords: number; cookies: number; history: number; bookmarks: number; tabs: number; pinned: number; errors: string[] }>(
        "ara-import-done",
        (e) => {
          const r = e.payload;
          const parts = [
            r.passwords && `${r.passwords} passwords`,
            r.cookies && "your sign-ins",
            r.tabs && `${r.tabs} tabs`,
            r.pinned && `${r.pinned} pinned`,
            r.bookmarks && `${r.bookmarks} bookmarks`,
            r.history && `${r.history.toLocaleString()} history items`,
          ].filter(Boolean);
          setToast(parts.length ? `Imported ${parts.join(", ")} from ${r.browser}` : `Nothing imported from ${r.browser}: ${r.errors[0] ?? ""}`);
          setTimeout(() => setToast(null), 6000);
        },
      ),
    ];
    onCleanup(() => {
      ro.disconnect();
      unlisten.forEach((u) => u.then((f) => f()));
    });
  });

  createEffect(() => api.trafficLights(lightsVisible()));

  // While the sidebar glides open or closed, re-measure every frame so the
  // page moves with it instead of jumping at the end.
  let follow = 0;
  createEffect(() => {
    placement();
    collapsed();
    store.focus_mode;
    cancelAnimationFrame(follow);
    const until = performance.now() + 420;
    const step = () => {
      measureNow();
      if (performance.now() < until) follow = requestAnimationFrame(step);
    };
    step();
  });

  let hideTimer: number | undefined;
  const reveal = () => {
    clearTimeout(hideTimer);
    if (settings().autohide) setPeekOpen(true);
  };
  const conceal = () => {
    clearTimeout(hideTimer);
    hideTimer = window.setTimeout(() => setPeekOpen(false), 500);
  };

  return (
    <div
      class="shell"
      data-placement={placement()}
      data-collapsed={String(collapsed())}
      data-focus={String(store.focus_mode)}
    >
      <Show when={settings().autohide && !store.focus_mode}>
        <div class="edge" onMouseEnter={reveal} />
      </Show>
      <Show
        when={vertical()}
        fallback={
          <div onMouseEnter={reveal} onMouseLeave={conceal} style={{ display: "contents" }}>
            <Strip />
          </div>
        }
      >
        <div onMouseEnter={reveal} onMouseLeave={conceal} style={{ display: "contents" }}>
          <Sidebar onNewSpace={() => setNewSpace(true)} />
        </div>
      </Show>
      <main class="stage">
        <div class="card">
          <Toolbar needsTraffic={needsTraffic()} collapsed={settings().autohide} />
          <div class="viewport" ref={viewport}>
            <Show when={showNtp()}>
              <NewTab />
            </Show>
            <Show when={findTab(store.state.active_tab)?.url === SETTINGS_URL}>
              <SettingsPage />
            </Show>
          </div>
        </div>
      </main>
      <Show when={newSpace()}>
        <NewSpace onClose={() => setNewSpace(false)} />
      </Show>
      <Show when={toast()}>
        <div class="toast">{toast()}</div>
      </Show>
      <Show when={savePrompt()}>
        <div class="save-prompt">
          <Icon name="key" />
          <span class="msg">
            {savePrompt()!.update ? "Update" : "Save"} password for <b>{savePrompt()!.username || "this login"}</b> on{" "}
            {hostOf(savePrompt()!.origin)}?
          </span>
          <button class="btn" onClick={() => (api.saveLogin(false), setSavePrompt(null))}>
            Not now
          </button>
          <button class="btn primary" onClick={() => (api.saveLogin(true), setSavePrompt(null))}>
            {savePrompt()!.update ? "Update" : "Save"}
          </button>
        </div>
      </Show>
    </div>
  );
}
