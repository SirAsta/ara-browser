import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { native } from "../api";
import { createEffect, createSignal, For, Match, on, onCleanup, onMount, Show, Switch } from "solid-js";
import { api, hostOf, prerenderSoon, prettyUrl, searchPlaceholder, store, type CmdItem } from "../api";
import { Icon } from "../components/Icon";
import { useTheme } from "../theme";
import "./overlay.css";

type SiteSearch = { keyword: string; name: string };

function itemIcon(it: CmdItem) {
  switch (it.kind) {
    case "navigate":
      return "arrowUpRight";
    case "search":
    case "siteSearch":
      return "search";
    case "switchTab":
      return "layout";
    case "openArchived":
      return "archive";
    case "history":
      return "clock";
    default:
      return "command";
  }
}

function ItemBody(props: { it: CmdItem }) {
  return (
    <Switch>
      <Match when={props.it.kind === "navigate" && (props.it as any)}>
        {(it) => (
          <>
            <span class="label">{prettyUrl(it().url)}</span>
            <span class="meta">Open</span>
          </>
        )}
      </Match>
      <Match when={props.it.kind === "search" && (props.it as any)}>
        {(it) => (
          <>
            <span class="label">{it().q}</span>
            <span class="meta">Search</span>
          </>
        )}
      </Match>
      <Match when={props.it.kind === "siteSearch" && (props.it as any)}>
        {(it) => (
          <>
            <span class="label">{it().q}</span>
            <span class="meta">Search {it().name}</span>
          </>
        )}
      </Match>
      <Match when={props.it.kind === "switchTab" && (props.it as any)}>
        {(it) => (
          <>
            <span class="label">{it().title}</span>
            <span class="sub">{hostOf(it().url)}</span>
            <span class="meta">Switch to tab · {it().space}</span>
          </>
        )}
      </Match>
      <Match when={props.it.kind === "openArchived" && (props.it as any)}>
        {(it) => (
          <>
            <span class="label">{it().title}</span>
            <span class="sub">{hostOf(it().url)}</span>
            <span class="meta">Archived</span>
          </>
        )}
      </Match>
      <Match when={props.it.kind === "history" && (props.it as any)}>
        {(it) => (
          <>
            <span class="label">{it().title || hostOf(it().url)}</span>
            <span class="sub">{hostOf(it().url)}</span>
            <span class="meta">History</span>
          </>
        )}
      </Match>
      <Match when={props.it.kind === "command" && (props.it as any)}>
        {(it) => (
          <>
            <span class="label">{it().title}</span>
            <Show when={it().shortcut}>
              <span class="kbd">{it().shortcut}</span>
            </Show>
          </>
        )}
      </Match>
    </Switch>
  );
}

function CommandBar() {
  let input!: HTMLInputElement;
  const [text, setText] = createSignal("");
  const [mode, setMode] = createSignal<SiteSearch | null>(null);
  const [items, setItems] = createSignal<CmdItem[]>([]);
  const [sel, setSel] = createSignal(0);
  const [sites, setSites] = createSignal<SiteSearch[]>([]);
  const replace = () => store.overlay.kind === "command" && store.overlay.replace;

  const query = async () => {
    const q = mode() ? `${mode()!.keyword}\t${text()}` : text();
    const res = await api.query(q);
    setItems(res);
    setSel(0);
    if (!replace()) prerenderSoon(res);
  };

  const focus = () => {
    input?.focus();
    input?.select();
  };

  onMount(async () => {
    if (!native) return;
    setSites(await invoke<SiteSearch[]>("site_searches"));
    const un = listen("ara-command-focus", () => {
      reset();
      focus();
    });
    onCleanup(() => un.then((f) => f()));
  });

  const reset = () => {
    const prefill = store.overlay.kind === "command" ? store.overlay.prefill : "";
    setMode(null);
    setText(prefill);
    if (input) input.value = prefill;
    query();
  };

  createEffect(
    on(
      () => store.overlay.kind === "command" && store.overlay.prefill,
      () => {
        reset();
        queueMicrotask(focus);
      },
    ),
  );

  const run = (it?: CmdItem) => {
    const item = it ?? items()[sel()];
    if (item) api.run(item, replace());
    else if (text().trim()) api.openInput(text(), replace());
  };

  const onKey = (e: KeyboardEvent) => {
    const n = items().length;
    if (e.key === "Escape") {
      e.preventDefault();
      if (mode()) {
        setMode(null);
        query();
      } else api.closeOverlay();
    } else if (e.key === "ArrowDown" || (e.key === "n" && e.ctrlKey)) {
      e.preventDefault();
      setSel((s) => (n ? (s + 1) % n : 0));
    } else if (e.key === "ArrowUp" || (e.key === "p" && e.ctrlKey)) {
      e.preventDefault();
      setSel((s) => (n ? (s - 1 + n) % n : 0));
    } else if (e.key === "Enter") {
      e.preventDefault();
      run();
    } else if (e.key === "Tab" && !mode()) {
      const kw = text().trim();
      const site = sites().find((s) => s.keyword === kw);
      if (site) {
        e.preventDefault();
        setMode(site);
        setText("");
        input.value = "";
        query();
      }
    } else if (e.key === "Backspace" && mode() && input.value === "") {
      setMode(null);
      query();
    }
  };

  return (
    <div class="palette" onClick={(e) => e.stopPropagation()}>
      <div class="field">
        <Show when={mode()} fallback={<Icon name="search" />}>
          <span class="chip-mode">{mode()!.name}</span>
        </Show>
        <input
          ref={input}
          spellcheck={false}
          autocomplete="off"
          placeholder={mode() ? `Search ${mode()!.name}` : replace() ? "Edit address or search" : searchPlaceholder()}
          onInput={(e) => {
            setText(e.currentTarget.value);
            query();
          }}
          onKeyDown={onKey}
        />
      </div>
      <Show when={items().length}>
        <div class="results">
          <For each={items()}>
            {(it, i) => (
              <div
                class={`result ${i() === sel() ? "sel" : ""}`}
                onMouseMove={() => setSel(i())}
                onClick={() => run(it)}
              >
                <Icon name={itemIcon(it)} />
                <ItemBody it={it} />
              </div>
            )}
          </For>
        </div>
      </Show>
      <div class="foot">
        <span>
          <b>↵</b> open
        </span>
        <span>
          <b>⇥</b> search a site
        </span>
        <span>
          <b>esc</b> close
        </span>
      </div>
    </div>
  );
}

function PeekFrame() {
  const r = () => {
    const v = store.viewport;
    const w = Math.round(v.w * 0.94);
    const h = Math.round(v.h * 0.94);
    return { x: v.x + Math.round((v.w - w) / 2), y: v.y + Math.round((v.h - h) / 2), w, h };
  };
  const url = () => (store.overlay.kind === "peek" ? store.overlay.url : "");
  return (
    <div
      class="peek-frame"
      style={{ left: `${r().x}px`, top: `${r().y}px`, width: `${r().w}px`, height: `${r().h}px` }}
      onClick={(e) => e.stopPropagation()}
    >
      <div class="peek-bar">
        <span class="peek-host">{hostOf(url())}</span>
        <button class="tool" title="Open as tab" onClick={() => api.peekPromote()}>
          <Icon name="arrowUpRight" /> Open
        </button>
        <button class="tool" title="Open in Little Window" onClick={() => api.peekToLittle()}>
          <Icon name="little" />
        </button>
        <button class="tool" title="Close (esc)" onClick={() => api.closeOverlay()}>
          <Icon name="x" />
        </button>
      </div>
    </div>
  );
}

export default function Overlay() {
  useTheme();
  onMount(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape" && store.overlay.kind === "peek") api.closeOverlay();
    };
    window.addEventListener("keydown", onKey);
    onCleanup(() => window.removeEventListener("keydown", onKey));
  });
  return (
    <div class={`scrim ${store.overlay.kind}`} onClick={() => api.closeOverlay()}>
      <Show when={store.overlay.kind === "command"}>
        <CommandBar />
      </Show>
      <Show when={store.overlay.kind === "peek"}>
        <PeekFrame />
      </Show>
    </div>
  );
}
