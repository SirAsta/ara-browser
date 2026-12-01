import { listen } from "@tauri-apps/api/event";
import { createEffect, createMemo, createSignal, For, onCleanup, onMount, Show } from "solid-js";
import { activeSpace, api, findTab, hostOf, native, searchPlaceholder, store, type UiNode, type UiTab } from "./api";
import { endDrag, startDrag } from "./dnd";
import { Favicon } from "./components/Favicon";
import { Icon } from "./components/Icon";
import { tabMenu } from "./components/menus";
import { Favorites, Sidebar } from "./components/Sidebar";
import { useTheme } from "./theme";
import { Mark } from "./components/Mark";

function ago(ms: number) {
  const m = Math.round((Date.now() - ms) / 60000);
  if (m < 1) return "just now";
  if (m < 60) return `${m}m ago`;
  const h = Math.round(m / 60);
  if (h < 24) return `${h}h ago`;
  return `${Math.round(h / 24)}d ago`;
}

function NewTabPage() {
  let input!: HTMLInputElement;
  const recent = () => store.state.archive.slice(0, 6);
  onMount(() => input?.focus());
  return (
    <div class="ntp">
      <div class="ntp-inner">
        <Mark class="ntp-logo" />
        <label class="ntp-search">
          <Icon name="search" />
          <input
            ref={input}
            spellcheck={false}
            autocomplete="off"
            placeholder={searchPlaceholder()}
            onKeyDown={(e) => {
              if (e.key === "Enter" && e.currentTarget.value.trim()) {
                api.openInput(e.currentTarget.value, false);
                e.currentTarget.value = "";
              }
            }}
          />
          <span class="kbd">⌘T</span>
        </label>
        <Show when={recent().length}>
          <section class="ntp-section">
            <h3>Jump back in</h3>
            <div class="ntp-cards">
              <For each={recent()}>
                {(a) => (
                  <button class="ntp-card" onClick={() => api.restoreArchived(a.index)} title={a.url}>
                    <span class="meta">
                      <Favicon url={a.url} src={a.favicon} />
                      {ago(a.archived_ms)}
                    </span>
                    <span class="title">{a.title}</span>
                    <span class="host">{hostOf(a.url)}</span>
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

function Toolbar(props: { needsTraffic: boolean; collapsed: boolean }) {
  const tab = () => findTab(store.state.active_tab);
  const split = () => store.state.visible.length > 1;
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
  const [copied, setCopied] = createSignal(false);

  return (
    <div class={`toolbar ${props.needsTraffic ? "needs-traffic" : ""}`} data-tauri-drag-region="deep">
      <Show when={props.collapsed}>
        <button class="tool" title="Show sidebar (⌘S)" onClick={() => api.settings({ autohide: false })}>
          <Icon name="sidebar" />
        </button>
      </Show>
      <button class="tool" title="Back (⌘[)" onClick={() => api.nav("back")}>
        <Icon name="back" />
      </button>
      <button class="tool" title="Forward (⌘])" onClick={() => api.nav("forward")}>
        <Icon name="forward" />
      </button>
      <button class="tool small" title="Reload (⌘R)" onClick={() => api.nav("reload")}>
        <Icon name="reload" />
      </button>
      <button class="address" onClick={() => api.commandBar(!!tab())} title={url()}>
        <Icon name="search" />
        <span class="bar" />
        <Show when={tab()} fallback={<span class="placeholder">{searchPlaceholder()}</span>}>
          <span class="host">{parts().host}</span>
          <span class="path">{parts().path}</span>
        </Show>
      </button>
      <Show when={store.shield.host}>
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
      <Show when={tab()}>
        <button
          class="tool"
          title="Copy clean link (⇧⌘C)"
          onClick={async () => {
            const u = new URL(url());
            for (const k of [...u.searchParams.keys()])
              if (/^utm_|^(fbclid|gclid|mc_eid|igshid|yclid|msclkid)$/i.test(k)) u.searchParams.delete(k);
            await navigator.clipboard.writeText(u.toString());
            setCopied(true);
            setTimeout(() => setCopied(false), 1200);
          }}
        >
          <Icon name={copied() ? "check" : "link"} />
        </button>
        <button
          class={`tool ${split() ? "on" : ""}`}
          title={split() ? "Close split (⌃⇧-)" : "Split view (⌃⇧=)"}
          onClick={() => (split() ? api.unsplit(store.state.active_tab!) : api.commandBar(false))}
        >
          <Icon name="split" />
        </button>
      </Show>
      <button class="tool" title="Little Window (⌥⌘N)" onClick={() => api.littleOpen()}>
        <Icon name="little" />
      </button>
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
              onClick={() => api.activate(t.id)}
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
        <button class="tool" title="New Tab (⌘T)" onClick={() => api.commandBar(false)}>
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
  const settings = () => store.state.settings;
  const placement = () => settings().placement;
  const vertical = () => placement() === "Left" || placement() === "Right";
  const [peekOpen, setPeekOpen] = createSignal(false);
  const collapsed = () => settings().autohide && !peekOpen();
  const [newSpace, setNewSpace] = createSignal(false);
  const [toast, setToast] = createSignal<string | null>(null);
  const needsTraffic = () =>
    store.focus_mode ||
    settings().autohide ||
    placement() === "Right" ||
    placement() === "Bottom";

  let viewport!: HTMLDivElement;
  let raf = 0;
  const measure = () => {
    cancelAnimationFrame(raf);
    raf = requestAnimationFrame(() => {
      if (!viewport) return;
      const r = viewport.getBoundingClientRect();
      api.setViewport(
        { x: Math.round(r.left), y: Math.round(r.top), w: Math.round(r.width), h: Math.round(r.height) },
        { x: 0, y: 0, w: window.innerWidth, h: window.innerHeight },
      );
    });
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
    ];
    onCleanup(() => {
      ro.disconnect();
      unlisten.forEach((u) => u.then((f) => f()));
    });
  });

  createEffect(() => {
    placement();
    collapsed();
    store.focus_mode;
    measure();
    setTimeout(measure, 260);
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
            <Show when={store.state.active_tab == null}>
              <NewTabPage />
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
    </div>
  );
}
