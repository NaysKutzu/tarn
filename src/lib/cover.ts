import { convertFileSrc } from '@tauri-apps/api/core';

/** FNV-1a 64 over the URL - must match `offline::cover_key` in Rust. */
function coverKey(url: string): string {
  let h = 0xcbf29ce484222325n;
  const bytes = new TextEncoder().encode(url);
  for (const b of bytes) {
    h ^= BigInt(b);
    h = (h * 0x100000001b3n) & 0xffffffffffffffffn;
  }
  return h.toString(16).padStart(16, '0');
}

/** Local copy of a downloaded cover (served by the `tarncover` protocol). */
export function localCover(url: string): string {
  return convertFileSrc(coverKey(url), 'tarncover');
}

function isYt3(url: string): boolean {
  return url.includes('yt3.ggpht.com') || url.includes('yt3.googleusercontent.com');
}

function isVideoId(id: string): boolean {
  return /^[\w-]{11}$/.test(id);
}

function coverUsable(url: string): boolean {
  return (
    url.startsWith('http') &&
    !url.includes('music.youtube.com/image/') &&
    !url.includes('/mixart')
  );
}

/** Public YouTube thumb - works in the webview without YTM cookies. */
export function ytThumb(id: string): string {
  return `https://i.ytimg.com/vi/${id}/hqdefault.jpg`;
}

/** Prefer API art; fall back to i.ytimg so the player bar is never blank. */
export function coverFor(t: { id: string; cover?: string | null } | null | undefined): string | null {
  if (!t?.id) return null;
  const c = t.cover;
  if (c && coverUsable(c)) return c;
  if (isVideoId(t.id)) return ytThumb(t.id);
  return c || null;
}

/** Rewrite YTM/Google CDN URLs to a requested pixel size (logical * DPR). */
export function sizedCover(url: string | null | undefined, w: number, h?: number): string {
  if (!url) return '';
  const width = Math.round(w);
  const height = Math.round(h ?? w);
  const yt = ytVideoThumb(url, width);
  if (yt) return yt;
  // Signed / special paths break if rewritten; mixart needs YTM cookies.
  if (
    url.includes('sqp=') ||
    url.includes('/pl_c/') ||
    url.includes('/s_p/') ||
    url.includes('/mixart') ||
    url.includes('music.youtube.com/image/')
  ) {
    return url;
  }
  // Channel avatars on yt3 only accept =sN-c-k-…; playlist/album art on
  // yt3 uses =wN-hN-l90-rj (avatar suffix 404s those).
  if (isYt3(url)) {
    const i = url.lastIndexOf('=');
    const base = i >= 0 ? url.slice(0, i) : url;
    if (url.includes('-c-k-') || /[=/]s\d+/.test(url)) {
      const s = Math.max(width, height);
      return `${base}=s${s}-c-k-c0x00ffffff-no-rj`;
    }
    return `${base}=w${width}-h${height}-l90-rj`;
  }
  if (url.includes('googleusercontent.com') || url.includes('ggpht.com')) {
    const i = url.lastIndexOf('=');
    if (i < 0) return url;
    const suffix = url.slice(i + 1);
    // Avatar-style size token - keep sN, don't force w/h.
    if (suffix.startsWith('s') && (suffix.includes('-c-k-') || suffix.includes('-c-c0x'))) {
      const s = Math.max(width, height);
      return `${url.slice(0, i)}=s${s}-c-k-c0x00ffffff-no-rj`;
    }
    // Cap DPR rewrites - huge w/h on small assets 404s for some album arts.
    const tw = Math.min(width, 544);
    const th = Math.min(height, 544);
    return `${url.slice(0, i)}=w${tw}-h${th}-l90-rj`;
  }
  return url;
}

const YT_THUMB = /^https:\/\/i\.ytimg\.com\/vi\/([\w-]{11})\/(\w+)\.jpg(\?.*)?$/;

/**
 * Video thumbs: default / hqdefault / sddefault are 4:3 with the 16:9 frame
 * letterboxed inside, so a square crop keeps the black bars. mqdefault
 * (320x180, always there) and hq720 (1280x720) are the bare 16:9 frame;
 * object-fit: cover then crops them cleanly. Cover.svelte steps hq720 down to
 * mqdefault when a video has no HD thumb.
 */
function ytVideoThumb(url: string, width: number): string | null {
  const m = YT_THUMB.exec(url);
  if (!m) return null;
  const [, id, name, query] = m;
  // A signed 16:9 variant is already cropped the way YouTube wants it.
  if (query && !/^(default|hqdefault|sddefault|\d)$/.test(name)) return url;
  return `https://i.ytimg.com/vi/${id}/${width > 320 ? 'hq720' : 'mqdefault'}.jpg`;
}

/**
 * i.ytimg answers a missing thumb (hq720 / maxres on videos without an HD
 * frame) with HTTP 404 *and* its grey 120x90 "no thumbnail" image. The webview
 * paints that body and fires `load`, not `error`, so check the size.
 */
export function isYtPlaceholder(el: HTMLImageElement): boolean {
  const u = el.currentSrc || el.src || '';
  return u.includes('i.ytimg.com/') && el.naturalWidth === 120 && el.naturalHeight === 90
    && !/\/default\.jpg/.test(u);
}

/** Next i.ytimg thumb to try after `url` failed, or null at the bottom. */
export function lowerYtThumb(url: string): string | null {
  const m = YT_THUMB.exec(url);
  if (!m) return null;
  const [, id, name] = m;
  if (name === 'mqdefault') return `https://i.ytimg.com/vi/${id}/hqdefault.jpg`;
  if (name === 'hqdefault' || name === 'default') return null;
  return `https://i.ytimg.com/vi/${id}/mqdefault.jpg`;
}

/** srcset for a displayed CSS size in px - 1x, 2x, 3x. */
export function srcsetFor(url: string | null | undefined, cssPx: number, square = true): string {
  if (!url) return '';
  const h = square ? cssPx : Math.round(cssPx * 0.4);
  return [1, 2, 3]
    .map((d) => `${sizedCover(url, cssPx * d, square ? cssPx * d : h * d)} ${d}x`)
    .join(', ');
}

export function bannerSrcset(url: string | null | undefined, cssW: number, cssH: number): string {
  if (!url) return '';
  return [1, 2, 3]
    .map((d) => `${sizedCover(url, cssW * d, cssH * d)} ${d}x`)
    .join(', ');
}

export function itemToTrack(it: {
  id: string;
  title: string;
  artists?: string[];
  artist_ids?: string[];
  album?: string | null;
  album_id?: string | null;
  duration?: number | null;
  cover?: string | null;
  is_video?: boolean;
  kind?: string;
}): import('./types').Track {
  return {
    id: it.id,
    title: it.title,
    artists: it.artists ?? [],
    artist_ids: it.artist_ids ?? [],
    album: it.album ?? null,
    album_id: it.album_id ?? null,
    duration: it.duration ?? null,
    cover: it.cover ?? null,
    is_video: !!(it.is_video || it.kind === 'video'),
  };
}

/** Fullscreen art sizes (css px): bg, small blurred placeholder, big art. */
const NP_SIZES: Array<[number, number]> = [[320, 200], [64, 64], [560, 560]];
const preloaded = new Map<string, HTMLImageElement>();

/** Warm the image cache with the exact URLs the fullscreen player will ask for. */
export function preloadNowCover(url: string | null | undefined) {
  if (!url || !/^https?:/.test(url)) return;
  for (const [w, h] of NP_SIZES) {
    const u = sizedCover(url, w * 2, h * 2);
    if (preloaded.has(u)) continue;
    const img = new Image();
    img.referrerPolicy = 'no-referrer';
    img.decoding = 'async';
    img.src = u;
    preloaded.set(u, img); // hold a ref so the request is not cancelled
    if (preloaded.size > 60) preloaded.delete(preloaded.keys().next().value!);
  }
}
