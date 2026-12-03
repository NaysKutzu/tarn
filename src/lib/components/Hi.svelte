<script lang="ts">
  import type { IconSvgElement } from '@hugeicons/svelte';

  let {
    icon,
    altIcon = undefined,
    showAlt = false,
    size = 22,
    strokeWidth = 1.75,
    color = 'currentColor',
    class: cls = '',
  }: {
    icon: IconSvgElement;
    altIcon?: IconSvgElement;
    showAlt?: boolean;
    size?: number;
    strokeWidth?: number;
    color?: string;
    class?: string;
  } = $props();

  // Rendered here instead of through HugeiconsIcon: that component wipes and
  // rebuilds the SVG's children (innerHTML = '') on every prop recompute, which
  // happens on each player update. A press that lands on a <path> that is then
  // replaced before mouseup gets no click in WebKitGTK, so buttons (the heart
  // above all) sometimes needed a second press on Linux.
  const kebab = (s: string) => s.replace(/([a-z0-9])([A-Z])/g, '$1-$2').toLowerCase();
  const sw = $derived(String(strokeWidth * (24 / size)));
  const parts = $derived(
    (showAlt && altIcon ? altIcon : icon).map(([tag, attrs]) => {
      const out: Record<string, string> = {};
      for (const [k, v] of Object.entries(attrs)) if (k !== 'key') out[kebab(k)] = String(v);
      out['stroke-width'] = sw;
      out.stroke = 'currentColor';
      return { tag, attrs: out };
    }),
  );
</script>

<svg
  xmlns="http://www.w3.org/2000/svg"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill="none"
  {color}
  class={cls}
  style="pointer-events: none"
  aria-hidden="true"
>
  {#each parts as p}
    <svelte:element this={p.tag} xmlns="http://www.w3.org/2000/svg" {...p.attrs} />
  {/each}
</svg>
