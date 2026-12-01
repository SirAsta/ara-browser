/** Ara's sunrise mark, drawn in the current text color. */
export function Mark(props: { class?: string }) {
  return (
    <svg class={props.class} viewBox="0 0 64 64" aria-hidden="true">
      <path d="M14 40a18 18 0 0 1 36 0z" fill="currentColor" />
      <rect x="9" y="44" width="46" height="4" rx="2" fill="currentColor" />
      <rect x="18" y="51" width="28" height="3.5" rx="1.75" fill="currentColor" opacity="0.55" />
    </svg>
  );
}
