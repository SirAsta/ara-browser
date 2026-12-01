import { createEffect, createSignal, onCleanup } from "solid-js";
import { activeSpace, store } from "./api";

/** Applies theme, density, motion and the Space accent to the document. */
export function useTheme() {
  const media = window.matchMedia("(prefers-color-scheme: dark)");
  const [systemDark, setSystemDark] = createSignal(media.matches);
  const onChange = (e: MediaQueryListEvent) => setSystemDark(e.matches);
  media.addEventListener("change", onChange);
  onCleanup(() => media.removeEventListener("change", onChange));

  createEffect(() => {
    const s = store.state.settings;
    const dark = s.theme === "Dark" || (s.theme === "System" && systemDark());
    const root = document.documentElement;
    root.dataset.theme = dark ? "dark" : "light";
    root.dataset.compact = String(s.compact);
    root.dataset.motion = s.reduce_motion ? "reduce" : "full";
    root.style.setProperty("--accent", activeSpace()?.accent ?? "#E8B04B");
  });
}
