import { createSignal } from "solid-js";
import { api, type Zone } from "./api";

export type Dragged = { kind: "tab"; id: number } | { kind: "folder"; id: number };
export type DropSpot = { key: string; where: "before" | "after" | "into" };

const [dragged, setDragged] = createSignal<Dragged | null>(null);
const [spot, setSpot] = createSignal<DropSpot | null>(null);
export { dragged, spot };

export function startDrag(e: DragEvent, d: Dragged) {
  setDragged(d);
  e.dataTransfer?.setData("text/plain", `${d.kind}:${d.id}`);
  if (e.dataTransfer) e.dataTransfer.effectAllowed = "move";
}

export function endDrag() {
  setDragged(null);
  setSpot(null);
}

/** Where a pointer at `e` falls on a row: top half → before, bottom → after,
 * middle band → into (folders only). */
export function hover(e: DragEvent, key: string, canInto: boolean) {
  e.preventDefault();
  const el = e.currentTarget as HTMLElement;
  const r = el.getBoundingClientRect();
  const y = (e.clientY - r.top) / r.height;
  const where = canInto && y > 0.25 && y < 0.75 ? "into" : y < 0.5 ? "before" : "after";
  setSpot({ key, where });
}

export function spotFor(key: string): string {
  const s = spot();
  if (!s || s.key !== key || !dragged()) return "";
  return `drop-${s.where}`;
}

/** Drops whatever is being dragged into `zone` at `index`. */
export async function dropInto(zone: Zone, index: number) {
  const d = dragged();
  endDrag();
  if (!d) return;
  if (d.kind === "tab") await api.moveTab(d.id, zone, index);
  else if (zone.zone === "pinned") await api.moveFolder(d.id, zone.folder, index);
}
