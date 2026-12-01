import { createEffect, createSignal, on, Show } from "solid-js";
import { hostOf } from "../api";

/** A stable, pleasant color for a site, from its host name. */
function hue(host: string) {
  let h = 0;
  for (const c of host) h = (h * 31 + c.charCodeAt(0)) % 360;
  return h;
}

/** A site icon, with a colored letter when the site has none. */
export function Favicon(props: { url: string; src: string | null; class?: string }) {
  const [failed, setFailed] = createSignal(false);
  createEffect(on(() => props.src, () => setFailed(false), { defer: true }));
  const host = () => hostOf(props.url);
  return (
    <Show
      when={props.src && !failed()}
      fallback={
        <span class={`favicon letter ${props.class ?? ""}`} style={{ "--h": hue(host()) }}>
          {(host()[0] ?? "•").toUpperCase()}
        </span>
      }
    >
      <img
        class={`favicon ${props.class ?? ""}`}
        src={props.src!}
        alt=""
        draggable={false}
        decoding="async"
        referrerpolicy="no-referrer"
        onError={() => setFailed(true)}
      />
    </Show>
  );
}
