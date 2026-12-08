<script lang="ts">
  import { tick } from 'svelte';
  import { sizedCover, srcsetFor, bannerSrcset, ytThumb, localCover, lowerYtThumb, isYtPlaceholder } from '../cover';
  import { off } from '../offline.svelte';

  let {
    src = null,
    alt = '',
    size = 152,
    width = 0,
    height = 0,
    round = false,
    banner = false,
    /** YouTube video id - last-resort thumb when CDN art 404s. */
    videoId = null,
    /** Load now at one fixed size (no lazy, no 1x/2x/3x srcset): for the player art. */
    eager = false,
    class: cls = '',
  }: {
    src?: string | null;
    alt?: string;
    size?: number;
    width?: number;
    height?: number;
    round?: boolean;
    banner?: boolean;
    videoId?: string | null;
    eager?: boolean;
    class?: string;
  } = $props();

  let w = $derived(width || size);
  let h = $derived(height || size);
  let srcUrl = $derived(src ? sizedCover(src, Math.round(w * 2), Math.round(h * 2)) : '');
  let srcset = $derived(
    src ? (banner ? bannerSrcset(src, w, h) : srcsetFor(src, w, w === h)) : '',
  );

  let broken = $state(false);
  let ready = $state(false);
  let imgEl = $state<HTMLImageElement | null>(null);
  let useOrig = $state(false);
  let fallback = $state<string | null>(null);
  // Downloaded art on disk: first choice when offline, last resort online.
  let useLocal = $state(false);
  let localTried = $state(false);

  $effect(() => {
    void src;
    broken = false;
    ready = false;
    useOrig = false;
    fallback = null;
    localTried = false;
    useLocal = off.offline && !!src && /^https?:/.test(src);
  });

  let shown = $derived(
    useLocal && src ? localCover(src) : fallback || (useOrig && src ? src : srcUrl),
  );
  let shownSet = $derived(eager || useLocal || fallback || useOrig ? '' : srcset);
  let empty = $derived(!src || src.includes('playlist-empty-state'));

  // Keep shimmer until the bitmap is actually painted (cached images often skip onload).
  $effect(() => {
    void shown;
    ready = false;
    const el = imgEl;
    if (!el) return;
    void tick().then(() => {
      if (imgEl !== el || !el.complete || el.naturalWidth <= 0) return;
      if (isYtPlaceholder(el)) onErr();
      else ready = true;
    });
  });

  function onErr() {
    ready = false;
    // The on-disk copy was the last thing to try (or missing while offline).
    if (useLocal) {
      useLocal = false;
      broken = true;
      return;
    }
    // Video thumbs: not every video has hq720 - step down the i.ytimg ladder
    // (hq720 -> mqdefault -> hqdefault) before the original URL, which is
    // usually the letterboxed hqdefault.
    // currentSrc: with a srcset the browser may have picked hq720 while `shown` is mqdefault.
    const lower = lowerYtThumb(imgEl?.currentSrc || shown);
    if (lower) {
      fallback = lower;
      return;
    }
    // Rewritten size failed - try the original URL from the API.
    if (!useOrig && !fallback && src && shown !== src) {
      useOrig = true;
      return;
    }
    // CDN / mixart 404 - public video thumb still loads without cookies.
    if (videoId && /^[\w-]{11}$/.test(videoId)) {
      const thumb = ytThumb(videoId);
      if (shown !== thumb && fallback !== thumb) {
        fallback = thumb;
        return;
      }
    }
    if (!localTried && src && /^https?:/.test(src)) {
      localTried = true;
      useLocal = true;
      return;
    }
    broken = true;
  }
</script>

{#if shown && !broken && !empty}
  <img
    bind:this={imgEl}
    class="{cls}{ready ? '' : ' shimmer'}"
    class:round
    class:wait={!ready}
    {alt}
    width={w}
    height={h}
    src={shown}
    srcset={shownSet}
    sizes="{w}px"
    referrerpolicy="no-referrer"
    draggable="false"
    loading={eager ? 'eager' : 'lazy'}
    decoding="async"
    onload={(e) => {
      // YouTube's grey "no thumbnail" image arrives as a successful load.
      if (isYtPlaceholder(e.currentTarget as HTMLImageElement)) onErr();
      else ready = true;
    }}
    onerror={onErr}
  />
{:else}
  <div
    class="ph {cls}"
    class:round
    class:ask={broken || empty}
    style="width:{w}px;height:{h}px"
    aria-hidden="true"
  >{#if broken || empty}?{/if}</div>
{/if}

<style>
  img {
    object-fit: cover;
    object-position: center;
  }
  /* Shimmer shows through until the bitmap paints. */
  img.wait {
    color: transparent;
  }
  img.round,
  .ph.round {
    border-radius: 50%;
  }
  .ph.ask {
    display: grid;
    place-items: center;
    color: var(--text-3, #6b7280);
    font-size: clamp(12px, 40%, 28px);
    font-weight: 600;
    line-height: 1;
    user-select: none;
  }
</style>
