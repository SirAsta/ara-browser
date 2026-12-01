import { createSignal, For, Show, type JSX } from "solid-js";
import { activeSpace, api, native, NEW_TAB_URL, niceTitle, prOf, store, type UiNode, type UiTab } from "../api";
import { dropInto, endDrag, hover, spotFor, startDrag } from "../dnd";
import { Favicon } from "./Favicon";
import { Icon } from "./Icon";
import { folderMenu, spaceMenu, tabMenu } from "./menus";

type ZoneName = "favorites" | "pinned" | "today";

function InlineEdit(props: { value: string; onDone: (v: string | null) => void }) {
  let input!: HTMLInputElement;
  queueMicrotask(() => {
    input?.focus();
    input?.select();
  });
  return (
    <input
      ref={input}
      value={props.value}
      onKeyDown={(e) => {
        if (e.key === "Enter") props.onDone(input.value.trim());
        if (e.key === "Escape") props.onDone(null);
        e.stopPropagation();
      }}
      onBlur={() => props.onDone(input.value.trim())}
    />
  );
}

export function TabRow(props: {
  tab: UiTab;
  zone: ZoneName;
  folder?: number | null;
  index: number;
}) {
  const [editing, setEditing] = createSignal(false);
  let hoverTimer: number | undefined;
  const active = () => store.state.active_tab === props.tab.id;
  const key = () => `tab-${props.tab.id}`;
  const drifted = () => props.tab.home_url != null && props.tab.home_url !== props.tab.url;
  const zone = () =>
    props.zone === "pinned"
      ? ({ zone: "pinned", folder: props.folder ?? null } as const)
      : ({ zone: props.zone } as { zone: "today" } | { zone: "favorites" });

  return (
    <div
      class={`row ${active() ? "active" : props.zone === "today" ? "muted" : ""} ${props.tab.sleeping ? "sleeping" : ""} ${spotFor(key())}`}
      draggable={!editing()}
      onDragStart={(e) => startDrag(e, { kind: "tab", id: props.tab.id })}
      onDragEnd={endDrag}
      onDragOver={(e) => hover(e, key(), false)}
      onDrop={(e) => {
        e.preventDefault();
        const after = (e.currentTarget as HTMLElement).classList.contains("drop-after");
        dropInto(zone(), props.index + (after ? 1 : 0));
      }}
      onMouseDown={(e) => e.button === 0 && !editing() && api.activate(props.tab.id)}
      onMouseEnter={() => {
        if (!props.tab.sleeping) return;
        hoverTimer = window.setTimeout(() => api.warm(props.tab.id), 90);
      }}
      onMouseLeave={() => clearTimeout(hoverTimer)}
      onDblClick={() => props.zone !== "today" && setEditing(true)}
      onAuxClick={(e) => e.button === 1 && api.close(props.tab.id)}
      onContextMenu={(e) => {
        e.preventDefault();
        tabMenu(props.tab, props.zone, () => setEditing(true));
      }}
      title={props.tab.url}
    >
      <Show when={!props.tab.url.startsWith("ara://")} fallback={<Icon name={props.tab.url === NEW_TAB_URL ? "tabs" : "settings"} />}>
        <Favicon url={props.tab.url} src={props.tab.favicon} />
      </Show>
      <span class="title">
        <Show when={editing()} fallback={niceTitle(props.tab)}>
          <InlineEdit
            value={props.tab.title}
            onDone={(v) => {
              setEditing(false);
              if (v !== null) api.rename(props.tab.id, v || null);
            }}
          />
        </Show>
      </span>
      <Show when={props.tab.audible}>
        <Icon name="volume" class="audio" />
      </Show>
      <span class="actions">
        <Show when={drifted()}>
          <button
            class="act"
            title="Back to pinned page"
            onClick={(e) => {
              e.stopPropagation();
              api.reset(props.tab.id);
            }}
          >
            <Icon name="minus" />
          </button>
        </Show>
        <button
          class="act"
          title={props.zone === "today" ? "Close" : "Unload"}
          onClick={(e) => {
            e.stopPropagation();
            api.close(props.tab.id);
          }}
        >
          <Icon name="x" />
        </button>
      </span>
    </div>
  );
}

function FolderRow(props: { node: Extract<UiNode, { kind: "folder" }>; parent: number | null; index: number }) {
  const [editing, setEditing] = createSignal(false);
  const key = () => `folder-${props.node.id}`;
  return (
    <div class={`folder ${props.node.collapsed ? "" : "open"}`}>
      <div
        class={`row ${spotFor(key())}`}
        draggable={!editing()}
        onDragStart={(e) => startDrag(e, { kind: "folder", id: props.node.id })}
        onDragEnd={endDrag}
        onDragOver={(e) => hover(e, key(), true)}
        onDrop={(e) => {
          e.preventDefault();
          const cls = (e.currentTarget as HTMLElement).classList;
          if (cls.contains("drop-into")) dropInto({ zone: "pinned", folder: props.node.id }, 1e9);
          else dropInto({ zone: "pinned", folder: props.parent }, props.index + (cls.contains("drop-after") ? 1 : 0));
        }}
        onClick={() => api.toggleFolder(props.node.id, !props.node.collapsed)}
        onDblClick={() => setEditing(true)}
        onContextMenu={(e) => {
          e.preventDefault();
          folderMenu(props.node.id, () => setEditing(true));
        }}
      >
        <Icon name="chevron" class="chev" />
        <span class="title">
          <Show when={editing()} fallback={props.node.name}>
            <InlineEdit
              value={props.node.name}
              onDone={(v) => {
                setEditing(false);
                if (v) api.renameFolder(props.node.id, v);
              }}
            />
          </Show>
        </span>
      </div>
      <Show when={!props.node.collapsed}>
        <div class="folder-children">
          <PinnedList nodes={props.node.children} parent={props.node.id} />
        </div>
      </Show>
    </div>
  );
}

function PinnedList(props: { nodes: UiNode[]; parent: number | null }) {
  // Pull request links live in the Pull Requests section instead.
  const nodes = () => props.nodes.filter((n) => n.kind === "folder" || !prOf(n.url));
  return (
    <For each={nodes()}>
      {(n, i) =>
        n.kind === "folder" ? (
          <FolderRow node={n} parent={props.parent} index={i()} />
        ) : (
          <TabRow tab={n} zone="pinned" folder={props.parent} index={i()} />
        )
      }
    </For>
  );
}

export function Favorites(props: { compact?: boolean }) {
  const favs = () => activeSpace()?.favorites ?? [];
  return (
    <div class={props.compact ? "favs" : "favorites"}>
      <For each={favs()}>
        {(t, i) => (
          <button
            class={`fav ${store.state.active_tab === t.id ? "active" : ""} ${t.sleeping ? "sleeping" : ""} ${spotFor(`fav-${t.id}`)}`}
            title={t.title}
            draggable={true}
            onDragStart={(e) => startDrag(e, { kind: "tab", id: t.id })}
            onDragEnd={endDrag}
            onDragOver={(e) => hover(e, `fav-${t.id}`, false)}
            onDrop={(e) => {
              e.preventDefault();
              dropInto({ zone: "favorites" }, i() + 1);
            }}
            onMouseDown={(e) => e.button === 0 && api.activate(t.id)}
            onMouseEnter={() => t.sleeping && api.warm(t.id)}
            onContextMenu={(e) => {
              e.preventDefault();
              tabMenu(t, "favorites", () => {});
            }}
          >
            <Favicon url={t.url} src={t.favicon} />
            <Show when={!t.sleeping && store.state.active_tab !== t.id}>
              <span class="dot" />
            </Show>
          </button>
        )}
      </For>
    </div>
  );
}

function Section(props: { label: string; children?: JSX.Element; onDrop?: () => void }) {
  return (
    <div
      class="section"
      onDragOver={(e) => props.onDrop && e.preventDefault()}
      onDrop={(e) => {
        e.preventDefault();
        props.onDrop?.();
      }}
    >
      {props.label}
      <span class="spacer" />
      {props.children}
    </div>
  );
}

function allTabs(nodes: UiNode[], out: UiTab[] = []): UiTab[] {
  for (const n of nodes) {
    if (n.kind === "tab") out.push(n);
    else allTabs(n.children, out);
  }
  return out;
}

/** Opens Settings at Connections. */
function openConnections() {
  sessionStorage.setItem("ara-settings-section", "connections");
  api.openSettings();
  window.dispatchEvent(new Event("ara-settings-section"));
}

/** Newest pull requests from GitHub, plus any PR tabs you have open. */
function PullRequests() {
  const [all, setAll] = createSignal(false);
  const items = () => {
    const sp = activeSpace();
    const tabs = [...(sp?.today ?? []), ...allTabs(sp?.pinned ?? [])].filter((t) => prOf(t.url));
    const byUrl = new Map(tabs.map((t) => [t.url.split("#")[0].split("?")[0], t] as const));
    const fromApi = (store.github?.prs ?? []).map((p) => ({ url: p.url, title: p.title, sub: `${p.repo} #${p.number}`, draft: p.draft, tab: byUrl.get(p.url) }));
    const seen = new Set(fromApi.map((p) => p.url));
    const fromTabs = tabs
      .filter((t) => !seen.has(t.url.split("#")[0].split("?")[0]))
      .map((t) => {
        const pr = prOf(t.url)!;
        return { url: t.url, title: t.title && t.title !== t.url ? t.title.replace(/ · .*$/, "").replace(/ by .*$/, "") : `${pr.repo} #${pr.number}`, sub: `${pr.repo} #${pr.number}`, draft: false, tab: t };
      });
    return [...fromApi, ...fromTabs];
  };
  const shown = () => (all() ? items() : items().slice(0, 5));
  return (
    <Show when={native || items().length}>
      <div class="group">
        <div class="section">
          Pull Requests
          <span class="spacer" />
          <Show when={items().length > 5}>
            <button class="mini" onClick={() => setAll(!all())}>
              {all() ? "Less" : `All ${items().length}`}
            </button>
          </Show>
          <Show when={store.github?.connected}>
            <button class="mini" onClick={() => api.githubRefresh()}>
              Refresh
            </button>
          </Show>
        </div>
        <Show
          when={items().length}
          fallback={
            <Show
              when={store.github?.connected}
              fallback={
                <div class="row muted" onMouseDown={(e) => e.button === 0 && openConnections()}>
                  <Icon name="github" />
                  <span class="title">Connect GitHub</span>
                </div>
              }
            >
              <div class="row muted">
                <Icon name="github" />
                <span class="title">No open pull requests</span>
              </div>
            </Show>
          }
        >
          <For each={shown()}>
            {(p) => (
              <div
                class={`row pr ${p.tab && store.state.active_tab === p.tab.id ? "active" : ""}`}
                title={`${p.title}\n${p.sub}`}
                onMouseDown={(e) => {
                  if (e.button !== 0) return;
                  if (p.tab) api.activate(p.tab.id);
                  else api.openUrl(p.url);
                }}
              >
                <Icon name={p.draft ? "prDraft" : "pr"} class={p.draft ? "pr-draft" : "pr-open"} />
                <span class="title">
                  <span class="pr-title">{p.title}</span>
                  <span class="pr-sub">#{p.sub.split("#")[1]}</span>
                </span>
              </div>
            )}
          </For>
        </Show>
      </div>
    </Show>
  );
}

export function SpaceSwitcher(props: { onNew: () => void }) {
  const [renaming, setRenaming] = createSignal<number | null>(null);
  return (
    <div class="side-foot">
      <button class="tool" title="Settings" onClick={() => api.openSettings()}>
        <Icon name="settings" />
      </button>
      <div class="spaces">
        <For each={store.state.spaces}>
          {(sp) => (
            <button
              class={`space-dot ${sp.id === store.state.active_space ? "active" : ""}`}
              style={{ "--space-accent": sp.accent }}
              title={sp.name}
              onClick={() => api.switchSpace(sp.id)}
              onContextMenu={(e) => {
                e.preventDefault();
                spaceMenu(sp.id, () => setRenaming(sp.id));
              }}
            >
              <Show when={sp.icon} fallback={<span class="pip" />}>
                {sp.icon}
              </Show>
            </button>
          )}
        </For>
      </div>
      <button class="tool" title="New Space" onClick={props.onNew}>
        <Icon name="plus" />
      </button>
      <Show when={renaming() !== null}>
        <div class="dialog-scrim" onClick={() => setRenaming(null)}>
          <div class="dialog" onClick={(e) => e.stopPropagation()}>
            <h2>Rename Space</h2>
            <InlineEdit
              value={store.state.spaces.find((s) => s.id === renaming())?.name ?? ""}
              onDone={(v) => {
                if (v) api.updateSpace(renaming()!, { name: v });
                setRenaming(null);
              }}
            />
          </div>
        </div>
      </Show>
    </div>
  );
}

export function Sidebar(props: { onNewSpace: () => void }) {
  const space = activeSpace;
  let wheel = 0;
  let cooldown = 0;
  const onWheel = (e: WheelEvent) => {
    if (Math.abs(e.deltaX) <= Math.abs(e.deltaY)) return;
    const now = performance.now();
    if (now < cooldown) return;
    wheel += e.deltaX;
    if (Math.abs(wheel) > 80) {
      api.stepSpace(wheel > 0 ? 1 : -1);
      wheel = 0;
      cooldown = now + 450;
    }
  };

  return (
    <aside class="sidebar" onWheel={onWheel}>
      <div class="side-head" data-tauri-drag-region="deep" />
      <Favorites />
      <div class="side-scroll">
        <PullRequests />
        <div class="group">
          <Section label="Bookmarks" onDrop={() => dropInto({ zone: "pinned", folder: null }, 1e9)}>
            <button class="mini" onClick={() => api.createFolder(null, "New Folder")}>
              New folder
            </button>
          </Section>
          <Show
            when={(space()?.pinned.length ?? 0) > 0}
            fallback={
              <div
                class="row muted"
                onDragOver={(e) => e.preventDefault()}
                onDrop={(e) => {
                  e.preventDefault();
                  dropInto({ zone: "pinned", folder: null }, 0);
                }}
              >
                <Icon name="pin" />
                <span class="title">Drag tabs here to keep them</span>
              </div>
            }
          >
            <PinnedList nodes={space()!.pinned} parent={null} />
          </Show>
        </div>
        <div class="group">
          <Section label="Tabs" onDrop={() => dropInto({ zone: "today" }, 0)}>
            <Show when={(space()?.today.length ?? 0) > 0}>
              <button class="mini" onClick={() => api.clearToday()}>
                Clear
              </button>
            </Show>
          </Section>
          <div class="row muted" onMouseDown={(e) => e.button === 0 && api.newTab()}>
            <Icon name="plus" />
            <span class="title">New Tab</span>
            <span class="kbd">⌘T</span>
          </div>
          <For each={(space()?.today ?? []).filter((t) => !prOf(t.url))}>{(t, i) => <TabRow tab={t} zone="today" index={i()} />}</For>
        </div>
      </div>
      <SpaceSwitcher onNew={props.onNewSpace} />
    </aside>
  );
}
