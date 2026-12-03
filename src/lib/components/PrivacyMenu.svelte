<script lang="ts">
  import { t as tr } from '../i18n.svelte';
  import Hi from './Hi.svelte';
  import { SquareLock02Icon, Link01Icon, Globe02Icon, Tick02Icon, ArrowDown01Icon } from '../icons';
  import type { PlaylistPrivacy } from '../api';

  let {
    value,
    busy = false,
    onchange,
  }: {
    value: PlaylistPrivacy;
    busy?: boolean;
    onchange: (v: PlaylistPrivacy) => void;
  } = $props();

  const OPTS: { value: PlaylistPrivacy; label: string; hint: string; icon: typeof SquareLock02Icon }[] = [
    { value: 'PUBLIC', label: 'Public', hint: 'Anyone can search for and see it', icon: Globe02Icon },
    { value: 'UNLISTED', label: 'Unlisted', hint: 'Only people with the link can see it', icon: Link01Icon },
    { value: 'PRIVATE', label: 'Private', hint: 'Only you can see it', icon: SquareLock02Icon },
  ];

  let open = $state(false);
  let root: HTMLDivElement | undefined = $state();
  let menu: HTMLDivElement | undefined = $state();
  /** Fixed position under the button: the page header clips overflow. */
  let pos = $state({ top: 0, left: 0 });

  function place() {
    const r = root?.getBoundingClientRect();
    if (!r) return;
    const w = 300;
    pos = { top: r.bottom + 6, left: Math.max(8, Math.min(r.left, window.innerWidth - w - 8)) };
  }
  function toggle() {
    if (!open) place();
    open = !open;
  }
  /** Lives in the app root so no overflow: hidden ancestor cuts it off. */
  function portal(node: HTMLElement) {
    (document.querySelector('.app') ?? document.body).appendChild(node);
  }
  const cur = $derived(OPTS.find((o) => o.value === value) ?? OPTS[2]);

  function pick(v: PlaylistPrivacy) {
    open = false;
    if (v !== value) onchange(v);
  }

  $effect(() => {
    if (!open) return;
    const onDoc = (e: PointerEvent) => {
      const t = e.target as Node;
      if (!root?.contains(t) && !menu?.contains(t)) open = false;
    };
    const shut = () => (open = false);
    window.addEventListener('resize', shut);
    window.addEventListener('scroll', shut, true);
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') open = false;
    };
    document.addEventListener('pointerdown', onDoc, true);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('pointerdown', onDoc, true);
      document.removeEventListener('keydown', onKey);
      window.removeEventListener('resize', shut);
      window.removeEventListener('scroll', shut, true);
    };
  });
</script>

<div class="pv" bind:this={root}>
  <button
    class="btn ghost"
    type="button"
    disabled={busy}
    aria-haspopup="menu"
    aria-expanded={open}
    title={tr('Who can see this playlist')}
    onclick={toggle}
  >
    <Hi icon={cur.icon} size={18} /> {tr(cur.label)}
    <span class="pv-caret" class:up={open}><Hi icon={ArrowDown01Icon} size={16} /></span>
  </button>
  {#if open}
    <div class="pv-menu" role="menu" use:portal bind:this={menu} style="top:{pos.top}px;left:{pos.left}px">
      {#each OPTS as o}
        <button class="pv-opt" class:sel={o.value === value} type="button" role="menuitemradio" aria-checked={o.value === value} onclick={() => pick(o.value)}>
          <Hi icon={o.icon} size={18} />
          <span class="pv-txt">
            <b>{tr(o.label)}</b>
            <span>{tr(o.hint)}</span>
          </span>
          {#if o.value === value}<span class="pv-tick"><Hi icon={Tick02Icon} size={16} /></span>{/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<style>
  .pv { position: relative; display: inline-flex; }
  .pv-caret { display: grid; margin-right: -4px; color: var(--text-3); transition: transform 160ms var(--ease); }
  .pv-caret.up { transform: rotate(180deg); }
  .pv-menu {
    position: fixed;
    z-index: 1500;
    width: 300px;
    animation: pv-in 140ms var(--ease) both;
    padding: 6px;
    border-radius: 12px;
    background: var(--bg-elev);
    border: 1px solid var(--line-2);
    box-shadow: var(--shadow);
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  @keyframes pv-in { from { opacity: 0; transform: translateY(-4px); } }
  .pv-opt {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 9px 10px;
    border: 0;
    border-radius: 8px;
    background: transparent;
    color: var(--text-2);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .pv-opt:hover, .pv-opt:focus-visible { background: var(--bg-hover); color: var(--text); outline: none; }
  .pv-opt.sel { color: var(--text); }
  .pv-txt { flex: 1; display: flex; flex-direction: column; gap: 1px; min-width: 0; }
  .pv-txt b { font-size: 14px; font-weight: 600; }
  .pv-txt span { font-size: 12px; color: var(--text-3); }
  .pv-tick { color: var(--accent); display: grid; }
</style>
