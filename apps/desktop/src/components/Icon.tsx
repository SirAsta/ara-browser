import { centralIcons } from "./central-icons";

export type IconName = keyof typeof centralIcons;

/** A Central Icon, sized by CSS and colored by `currentColor`. */
export function Icon(props: { name: IconName | string; class?: string; title?: string }) {
  return (
    <svg
      class={`icon ${props.class ?? ""}`}
      viewBox="0 0 24 24"
      fill="none"
      role={props.title ? "img" : undefined}
      aria-label={props.title}
      aria-hidden={props.title ? undefined : "true"}
      innerHTML={centralIcons[props.name] ?? centralIcons.globe}
    />
  );
}
