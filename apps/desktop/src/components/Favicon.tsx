import { createEffect, createSignal, on, Show } from "solid-js";
import { hostOf } from "../api";

/** A site icon with a lettered fallback when the page has none or it fails to load. */
export function Favicon(props: { url: string; src: string | null; class?: string }) {
  const [failed, setFailed] = createSignal(false);
  createEffect(on(() => props.src, () => setFailed(false), { defer: true }));
  const letter = () => (hostOf(props.url)[0] ?? "•").toUpperCase();
  return (
    <Show
      when={props.src && !failed()}
      fallback={<span class={`favicon letter ${props.class ?? ""}`}>{letter()}</span>}
    >
      <img
        class={`favicon ${props.class ?? ""}`}
        src={props.src!}
        alt=""
        draggable={false}
        referrerpolicy="no-referrer"
        onError={() => setFailed(true)}
      />
    </Show>
  );
}
