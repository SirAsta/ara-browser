import type { JSX } from "solid-js";

// Factories, not elements: a Solid JSX element is a real DOM node and can only live in one place.
const paths: Record<string, () => JSX.Element> = {
  back: () => <path d="M15 18l-6-6 6-6" />,
  forward: () => <path d="M9 18l6-6-6-6" />,
  reload: () => (
    <>
      <path d="M20 11a8 8 0 1 0-2.3 5.7" />
      <path d="M20 4v7h-7" />
    </>
  ),
  sidebar: () => (
    <>
      <rect x="3" y="4.5" width="18" height="15" rx="3" />
      <path d="M9.5 4.5v15" />
    </>
  ),
  plus: () => <path d="M12 5v14M5 12h14" />,
  x: () => <path d="M6 6l12 12M18 6L6 18" />,
  minus: () => <path d="M6 12h12" />,
  chevron: () => <path d="M9 6l6 6-6 6" />,
  shield: () => <path d="M12 3l7 3v5.5c0 4.2-3 7.8-7 9-4-1.2-7-4.8-7-9V6z" />,
  shieldOff: () => (
    <>
      <path d="M12 3l7 3v5.5c0 4.2-3 7.8-7 9-4-1.2-7-4.8-7-9V6z" />
      <path d="M4 4l16 16" />
    </>
  ),
  link: () => (
    <>
      <path d="M10 14a4.5 4.5 0 0 0 6.4 0l3-3a4.5 4.5 0 0 0-6.4-6.4l-1 1" />
      <path d="M14 10a4.5 4.5 0 0 0-6.4 0l-3 3a4.5 4.5 0 0 0 6.4 6.4l1-1" />
    </>
  ),
  split: () => (
    <>
      <rect x="3" y="4.5" width="18" height="15" rx="3" />
      <path d="M12 4.5v15" />
    </>
  ),
  volume: () => (
    <>
      <path d="M4 9.5v5h3.5L12 18V6L7.5 9.5z" />
      <path d="M15.5 9a4 4 0 0 1 0 6M18 6.5a7.5 7.5 0 0 1 0 11" />
    </>
  ),
  folder: () => <path d="M3.5 7.5a2 2 0 0 1 2-2h4l2 2h7a2 2 0 0 1 2 2v7.5a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2z" />,
  search: () => (
    <>
      <circle cx="11" cy="11" r="6.5" />
      <path d="M20 20l-4.2-4.2" />
    </>
  ),
  globe: () => (
    <>
      <circle cx="12" cy="12" r="8.5" />
      <path d="M3.5 12h17M12 3.5c2.5 2.6 3.5 5.6 3.5 8.5s-1 5.9-3.5 8.5c-2.5-2.6-3.5-5.6-3.5-8.5s1-5.9 3.5-8.5z" />
    </>
  ),
  arrowUpRight: () => <path d="M7 17L17 7M9 7h8v8" />,
  command: () => <path d="M9 6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3z" />,
  little: () => (
    <>
      <rect x="3" y="4.5" width="18" height="15" rx="3" />
      <rect x="12" y="11" width="6.5" height="6" rx="1.5" />
    </>
  ),
  archive: () => (
    <>
      <rect x="3.5" y="4.5" width="17" height="4" rx="1.5" />
      <path d="M5 8.5V18a1.5 1.5 0 0 0 1.5 1.5h11A1.5 1.5 0 0 0 19 18V8.5M10 12.5h4" />
    </>
  ),
  pin: () => <path d="M14.5 4.5l5 5-3 1.5-3.5 3.5.5 4-1.5 1.5-3.5-3.5L4.5 20.5M8.5 12.5l3 3" />,
  wand: () => <path d="M5 19L15.5 8.5M14 4v3M19.5 9.5h-3M18 5.5l-2 2M10.5 4.5l.8 1.6M19.5 13.5l-1.6-.8" />,
  sparkleOff: () => <path d="M4 12h16" />,
  sun: () => (
    <>
      <circle cx="12" cy="12" r="4" />
      <path d="M12 2.5v2M12 19.5v2M2.5 12h2M19.5 12h2M5.3 5.3l1.4 1.4M17.3 17.3l1.4 1.4M5.3 18.7l1.4-1.4M17.3 6.7l1.4-1.4" />
    </>
  ),
  moon: () => <path d="M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z" />,
  layout: () => (
    <>
      <rect x="3" y="4.5" width="18" height="15" rx="3" />
      <path d="M3 9.5h18" />
    </>
  ),
};

export function Icon(props: { name: keyof typeof paths | string; class?: string; title?: string }) {
  return (
    <svg class={`icon ${props.class ?? ""}`} viewBox="0 0 24 24" aria-hidden={props.title ? undefined : "true"}>
      {props.title && <title>{props.title}</title>}
      {(paths[props.name] ?? paths.globe)()}
    </svg>
  );
}
