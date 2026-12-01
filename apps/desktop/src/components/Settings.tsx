import { listen } from "@tauri-apps/api/event";
import { createResource, createSignal, For, type JSX, onCleanup, onMount, Show } from "solid-js";
import { api, hostOf, native, store, type Placement, type Settings as S, type Theme } from "../api";
import { Favicon } from "./Favicon";
import { Icon } from "./Icon";

type Section = "general" | "connections" | "import" | "passwords" | "privacy" | "ai" | "about";

const SECTIONS: [Section, string, string][] = [
  ["general", "General", "settings"],
  ["connections", "Connections", "github"],
  ["import", "Import", "download"],
  ["passwords", "Passwords", "key"],
  ["privacy", "Privacy & Shield", "shield"],
  ["ai", "AI & Agents", "sparkle"],
  ["about", "About", "bolt"],
];

const ENGINES: [string, string][] = [
  ["Google", "https://www.google.com/search?q={q}"],
  ["DuckDuckGo", "https://duckduckgo.com/?q={q}"],
  ["Bing", "https://www.bing.com/search?q={q}"],
  ["Brave", "https://search.brave.com/search?q={q}"],
  ["Kagi", "https://kagi.com/search?q={q}"],
  ["Ecosia", "https://www.ecosia.org/search?q={q}"],
];

const BROWSERS: [string, string, string][] = [
  ["dia", "Dia", "Passwords, sign-ins, pinned and open tabs, bookmarks, history"],
  ["chrome", "Chrome", "Passwords, sign-ins, bookmarks, history, open tabs"],
  ["arc", "Arc", "Passwords, sign-ins, bookmarks, history, open tabs"],
  ["brave", "Brave", "Passwords, sign-ins, bookmarks, history, open tabs"],
];

const PROVIDERS: [string, string][] = [
  ["anthropic", "Anthropic"],
  ["openai", "OpenAI"],
  ["google", "Google"],
  ["local", "Local model (OpenAI-compatible)"],
];

function Row(props: { title: string; detail?: string; children: JSX.Element }) {
  return (
    <div class="set-row">
      <div class="set-text">
        <div class="set-title">{props.title}</div>
        <Show when={props.detail}>
          <div class="set-detail">{props.detail}</div>
        </Show>
      </div>
      <div class="set-control">{props.children}</div>
    </div>
  );
}

function Toggle(props: { on: boolean; onChange: (v: boolean) => void }) {
  return (
    <button class={`toggle ${props.on ? "on" : ""}`} role="switch" aria-checked={props.on} onClick={() => props.onChange(!props.on)}>
      <span />
    </button>
  );
}

function Choice<T extends string>(props: { value: T; options: [T, string][]; onChange: (v: T) => void }) {
  return (
    <div class="choice">
      <For each={props.options}>
        {([v, label]) => (
          <button class={v === props.value ? "on" : ""} onClick={() => props.onChange(v)}>
            {label}
          </button>
        )}
      </For>
    </div>
  );
}

const set = (patch: Partial<S>) => api.settings(patch);

function General() {
  const s = () => store.state.settings;
  return (
    <>
      <Row title="Search engine" detail="Used by the address bar, the Command Bar and the New Tab page.">
        <select value={s().search_template} onChange={(e) => set({ search_template: e.currentTarget.value })}>
          <For each={ENGINES}>{([name, url]) => <option value={url}>{name}</option>}</For>
        </select>
      </Row>
      <Row title="Tabs" detail="Where your tabs live. You can switch any time with ⌃⌘1–4.">
        <Choice<Placement>
          value={s().placement}
          options={[
            ["Left", "Left"],
            ["Right", "Right"],
            ["Top", "Top"],
            ["Bottom", "Bottom"],
          ]}
          onChange={(v) => set({ placement: v })}
        />
      </Row>
      <Row title="Appearance">
        <Choice<Theme>
          value={s().theme}
          options={[
            ["System", "System"],
            ["Light", "Light"],
            ["Dark", "Dark"],
          ]}
          onChange={(v) => set({ theme: v })}
        />
      </Row>
      <Row title="Compact sidebar" detail="Tighter rows for lots of tabs.">
        <Toggle on={s().compact} onChange={(v) => set({ compact: v })} />
      </Row>
      <Row title="Reduce motion">
        <Toggle on={s().reduce_motion} onChange={(v) => set({ reduce_motion: v })} />
      </Row>
    </>
  );
}

function Connections() {
  const gh = () => store.github;
  const [token, setToken] = createSignal("");
  const [err, setErr] = createSignal<string | null>(null);
  const connect = async (t?: string) => {
    setErr(null);
    try {
      await api.githubConnect(t);
      setToken("");
    } catch (e) {
      setErr(String(e));
    }
  };
  return (
    <>
      <p class="set-intro">
        Connect GitHub to see your newest open pull requests at the top of the sidebar — ones you opened, were asked to
        review, or are mentioned in. Your token is kept in Ara's encrypted vault and is only sent to GitHub.
      </p>
      <Row
        title="GitHub"
        detail={
          gh()?.connected
            ? gh()?.error
              ? `Connected, but GitHub said: ${gh()!.error}`
              : `Connected · ${gh()?.prs.length ?? 0} open pull requests`
            : "Not connected"
        }
      >
        <Show
          when={gh()?.connected}
          fallback={
            <button class="btn primary" onClick={() => connect()}>
              Use GitHub CLI login
            </button>
          }
        >
          <button class="btn" onClick={() => api.githubRefresh()}>
            Refresh
          </button>
          <button class="btn" onClick={() => api.githubDisconnect()}>
            Disconnect
          </button>
        </Show>
      </Row>
      <Show when={!gh()?.connected}>
        <Row title="Or paste a token" detail="A fine-grained token with read access to pull requests works.">
          <input class="set-input" type="password" placeholder="ghp_… or github_pat_…" value={token()} onInput={(e) => setToken(e.currentTarget.value)} />
          <button class="btn primary" disabled={!token().trim()} onClick={() => connect(token())}>
            Connect
          </button>
        </Row>
      </Show>
      <Show when={err()}>
        <div class="set-note">{err()}</div>
      </Show>
    </>
  );
}

function Import() {
  const [busy, setBusy] = createSignal<string | null>(null);
  const [result, setResult] = createSignal<string | null>(null);
  onMount(() => {
    if (!native) return;
    const un = listen<{ browser: string; passwords: number; tabs: number; pinned: number; bookmarks: number; history: number; cookies: number; errors: string[] }>(
      "ara-import-done",
      (e) => {
        const r = e.payload;
        setBusy(null);
        setResult(
          `${r.browser}: ${r.passwords} passwords, ${r.cookies ? "sign-ins" : "no sign-ins"}, ${r.tabs + r.pinned} tabs, ${r.bookmarks} bookmarks, ${r.history.toLocaleString()} history items` +
            (r.errors.length ? ` — ${r.errors[0]}` : ""),
        );
      },
    );
    onCleanup(() => un.then((f) => f()));
  });
  return (
    <>
      <p class="set-intro">
        Bring everything over in one click. Passwords and sign-ins are decrypted on this Mac with the other browser's
        key — macOS asks you to allow that once. Nothing leaves your computer.
      </p>
      <For each={BROWSERS}>
        {([id, name, what]) => (
          <Row title={name} detail={what}>
            <button
              class="btn primary"
              disabled={busy() !== null}
              onClick={() => {
                setBusy(id);
                setResult(null);
                api.importBrowser(id);
              }}
            >
              {busy() === id ? "Importing…" : "Import"}
            </button>
          </Row>
        )}
      </For>
      <Show when={result()}>
        <div class="set-note">{result()}</div>
      </Show>
    </>
  );
}

function Passwords() {
  const [list, { refetch }] = createResource(() => api.passwords());
  const [q, setQ] = createSignal("");
  const shown = () => (list() ?? []).filter((p) => !q() || `${p.origin} ${p.username}`.toLowerCase().includes(q().toLowerCase()));
  return (
    <>
      <p class="set-intro">
        Saved in Ara and encrypted with a key kept in your macOS Keychain. Ara fills them when you click into a login
        field, and offers to save new ones.
      </p>
      <input class="set-search" placeholder="Search passwords" value={q()} onInput={(e) => setQ(e.currentTarget.value)} />
      <div class="set-list">
        <Show when={shown().length} fallback={<div class="set-empty">No saved passwords yet. Import them from Dia or Chrome.</div>}>
          <For each={shown()}>
            {(p) => (
              <div class="set-item">
                <Favicon url={p.origin} src={`${p.origin}/favicon.ico`} />
                <span class="set-item-main">{hostOf(p.origin)}</span>
                <span class="set-item-sub">{p.username || "—"}</span>
                <button
                  class="tool small"
                  title="Delete"
                  onClick={async () => {
                    await api.deletePassword(p.origin, p.username);
                    refetch();
                  }}
                >
                  <Icon name="trash" />
                </button>
              </div>
            )}
          </For>
        </Show>
      </div>
    </>
  );
}

function Privacy() {
  const s = () => store.state.settings;
  const [relaxed, { refetch }] = createResource(() => api.relaxedSites());
  const [cleared, setCleared] = createSignal(false);
  return (
    <>
      <Row title="Pre-load while typing" detail="Ara starts loading the top result as you type, so Enter shows it instantly. Queries go only to your search engine.">
        <Toggle on={s().preload} onChange={(v) => set({ preload: v })} />
      </Row>
      <Row title="Clear history" detail="Removes visited pages from suggestions. Tabs and bookmarks stay.">
        <button
          class="btn"
          onClick={async () => {
            await api.clearHistory();
            setCleared(true);
          }}
        >
          {cleared() ? "Cleared" : "Clear"}
        </button>
      </Row>
      <h4 class="set-h">Sites where Shield is off</h4>
      <div class="set-list">
        <Show when={relaxed()?.length} fallback={<div class="set-empty">Shield blocks ads and trackers everywhere.</div>}>
          <For each={relaxed()}>
            {(h) => (
              <div class="set-item">
                <Icon name="shieldOff" />
                <span class="set-item-main">{h}</span>
                <button
                  class="btn"
                  onClick={async () => {
                    await api.unrelaxSite(h);
                    refetch();
                  }}
                >
                  Block again
                </button>
              </div>
            )}
          </For>
        </Show>
      </div>
    </>
  );
}

function Ai() {
  const s = () => store.state.settings;
  const [key, setKey] = createSignal("");
  const [saved, { refetch }] = createResource(() => s().ai_provider, (p) => api.hasAiKey(p));
  return (
    <>
      <p class="set-intro">
        AI is off unless you turn it on. When it's off, nothing in Ara talks to a model and no AI buttons appear. When
        on, you bring your own key, choose the provider, and every agent action shows its plan and asks before it acts.
      </p>
      <Row title="Enable AI & Agents" detail="One switch for every AI feature.">
        <Toggle on={s().ai_enabled} onChange={(v) => set({ ai_enabled: v })} />
      </Row>
      <Show when={s().ai_enabled}>
        <Row title="Provider">
          <select value={s().ai_provider} onChange={(e) => set({ ai_provider: e.currentTarget.value })}>
            <For each={PROVIDERS}>{([id, name]) => <option value={id}>{name}</option>}</For>
          </select>
        </Row>
        <Row title="API key" detail={saved() ? "A key is saved in your Keychain-protected vault." : "Stored encrypted on this Mac only."}>
          <input class="set-input" type="password" placeholder={saved() ? "••••••••" : "Paste key"} value={key()} onInput={(e) => setKey(e.currentTarget.value)} />
          <button
            class="btn primary"
            disabled={!key().trim()}
            onClick={async () => {
              await api.setAiKey(s().ai_provider, key());
              setKey("");
              refetch();
            }}
          >
            Save
          </button>
        </Row>
        <div class="set-note">Agents arrive in an upcoming update; your key and provider will be ready for them.</div>
      </Show>
    </>
  );
}

function About() {
  return (
    <>
      <p class="set-intro">
        Ara is a fast, calm, private browser. Local-first: no account, no telemetry, no Ara servers.
      </p>
      <Row title="Version">
        <span class="set-value">0.1.0</span>
      </Row>
      <Row title="Engine" detail="System WebKit, driven by Ara's Rust core.">
        <span class="set-value">WebKit</span>
      </Row>
      <Row title="Source" detail="Open source under MIT or Apache-2.0.">
        <span class="set-value">github.com/samfiainc/ara-browser</span>
      </Row>
    </>
  );
}

/** Ara's Settings page, drawn in the content card like the New Tab page. */
export function SettingsPage() {
  const wanted = () => (sessionStorage.getItem("ara-settings-section") as Section | null) ?? "general";
  const [section, setSection] = createSignal<Section>(wanted());
  onMount(() => {
    sessionStorage.removeItem("ara-settings-section");
    const jump = () => {
      setSection(wanted());
      sessionStorage.removeItem("ara-settings-section");
    };
    window.addEventListener("ara-settings-section", jump);
    onCleanup(() => window.removeEventListener("ara-settings-section", jump));
  });
  return (
    <div class="settings">
      <nav class="set-nav">
        <h2>Settings</h2>
        <For each={SECTIONS}>
          {([id, label, icon]) => (
            <button class={`set-tab ${section() === id ? "on" : ""}`} onClick={() => setSection(id)}>
              <Icon name={icon} />
              {label}
            </button>
          )}
        </For>
      </nav>
      <div class="set-body">
        <h3>{SECTIONS.find((s) => s[0] === section())![1]}</h3>
        <Show when={section() === "general"}>
          <General />
        </Show>
        <Show when={section() === "connections"}>
          <Connections />
        </Show>
        <Show when={section() === "import"}>
          <Import />
        </Show>
        <Show when={section() === "passwords"}>
          <Passwords />
        </Show>
        <Show when={section() === "privacy"}>
          <Privacy />
        </Show>
        <Show when={section() === "ai"}>
          <Ai />
        </Show>
        <Show when={section() === "about"}>
          <About />
        </Show>
      </div>
    </div>
  );
}
