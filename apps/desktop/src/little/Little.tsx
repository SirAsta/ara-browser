import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { createSignal, onCleanup, onMount } from "solid-js";
import { api } from "../api";
import { Icon } from "../components/Icon";
import { useTheme } from "../theme";
import "./little.css";

export default function Little() {
  useTheme();
  const label = getCurrentWindow().label;
  const [url, setUrl] = createSignal("");
  let input!: HTMLInputElement;

  onMount(() => {
    input.focus();
    const un = listen<{ label: string; url?: string; title?: string }>("ara-little", (e) => {
      if (!e.payload.label.startsWith(label + "-")) return;
      if (e.payload.url) {
        setUrl(e.payload.url);
        if (document.activeElement !== input) input.value = e.payload.url;
      }
      if (e.payload.title) getCurrentWindow().setTitle(e.payload.title);
    });
    onCleanup(() => un.then((f) => f()));
  });

  return (
    <div class="little" data-tauri-drag-region="deep">
      <button class="tool" title="Back" onClick={() => api.littleNav(label, -1)}>
        <Icon name="back" />
      </button>
      <button class="tool" title="Forward" onClick={() => api.littleNav(label, 1)}>
        <Icon name="forward" />
      </button>
      <input
        ref={input}
        class="little-field"
        spellcheck={false}
        placeholder="Search or type a URL"
        onFocus={(e) => e.currentTarget.select()}
        onKeyDown={(e) => {
          if (e.key === "Enter") {
            api.littleNavigate(label, e.currentTarget.value);
            e.currentTarget.blur();
          }
          if (e.key === "Escape") {
            e.currentTarget.value = url();
            e.currentTarget.blur();
          }
        }}
      />
      <button class="tool promote" title="Open in Ara" onClick={() => api.littlePromote(label)}>
        <Icon name="arrowUpRight" />
        <span>Open in Ara</span>
      </button>
    </div>
  );
}
