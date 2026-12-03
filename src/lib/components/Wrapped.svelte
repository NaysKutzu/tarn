<script lang="ts">
  // Story-style recap of the local listen history: one big fact per slide,
  // auto-advancing, then a summary card. Everything comes from `Summary`.
  import { onMount } from 'svelte';
  import { t as tr } from '../i18n.svelte';
  import type { Track } from '../types';
  import Cover from './Cover.svelte';
  import Hi from './Hi.svelte';
  import { Cancel01Icon } from '../icons';
  import { fmtListen, type Summary } from '../stats';

  let {
    s,
    title,
    subtitle,
    artistCover,
    onPlay,
    onArtist,
    onClose,
  }: {
    s: Summary;
    title: string;
    subtitle: string;
    artistCover: (a: { id: string | null; cover: string | null }) => string | null;
    onPlay: (tracks: Track[], index: number) => void;
    onArtist: (id: string) => void;
    onClose: () => void;
  } = $props();

  type SlideId = 'intro' | 'minutes' | 'artist' | 'songs' | 'album' | 'clock' | 'streak' | 'outro';
  const SLIDE_MS = 7000;

  const topArtist = $derived(s.topArtists[0] ?? null);
  const topSong = $derived(s.topTracks[0] ?? null);
  const topAlbum = $derived(s.topAlbums[0] ?? null);
  const artistArt = $derived(topArtist ? artistCover(topArtist.item) : null);

  const slides = $derived<SlideId[]>([
    'intro',
    'minutes',
    ...(topArtist ? (['artist'] as const) : []),
    ...(s.topTracks.length ? (['songs'] as const) : []),
    ...(topAlbum && topAlbum.plays > 1 ? (['album'] as const) : []),
    'clock',
    ...(s.longestStreak > 1 || s.busiestDay ? (['streak'] as const) : []),
    'outro',
  ]);

  let idx = $state(0);
  let elapsed = $state(0);
  let held = $state(false);
  const cur = $derived(slides[Math.min(idx, slides.length - 1)]);
  const last = $derived(idx >= slides.length - 1);

  function go(n: number) {
    if (n < 0) n = 0;
    if (n > slides.length - 1) return;
    idx = n;
    elapsed = 0;
  }
  const next = () => go(idx + 1);
  const prev = () => go(idx - 1);

  onMount(() => {
    let raf = 0;
    let t0 = performance.now();
    const tick = (now: number) => {
      const dt = now - t0;
      t0 = now;
      if (!held && !last && !document.hidden) {
        elapsed += dt;
        if (elapsed >= SLIDE_MS) next();
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    // Capture phase on window runs before the app's own shortcut listener.
    window.addEventListener('keydown', onKey, true);
    return () => {
      cancelAnimationFrame(raf);
      window.removeEventListener('keydown', onKey, true);
    };
  });

  function onKey(e: KeyboardEvent) {
    // Own the keyboard while open: Space must not also play/pause.
    e.stopPropagation();
    if (e.key === 'Escape') onClose();
    else if (e.key === 'ArrowRight' || e.key === ' ' || e.key === 'Enter') next();
    else if (e.key === 'ArrowLeft') prev();
    else return;
    e.preventDefault();
  }

  /** Tap the left third to go back, anywhere else to go on. */
  function onTap(e: MouseEvent) {
    if ((e.target as HTMLElement).closest('button, a')) return;
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    if (e.clientX - r.left < r.width / 3) prev();
    else next();
  }

  /** Render into the app root: an ancestor with transform / contain would
   *  otherwise trap the fixed overlay inside the page and clip its chrome. */
  function portal(node: HTMLElement) {
    (document.querySelector('.app') ?? document.body).appendChild(node);
  }

  // ---- facts -------------------------------------------------------------

  const minutes = $derived(Math.round(s.secs / 60));
  const minutesLine = $derived.by(() => {
    const days = s.secs / 86400;
    if (days >= 1) return tr("That's {n} full days of music.", { n: days.toFixed(1).replace(/\.0$/, '') });
    const albums = Math.max(1, Math.round(minutes / 45));
    return albums > 1
      ? tr("That's about {n} albums back to back.", { n: albums })
      : tr('A good start. Keep the music going.');
  });

  const artistShare = $derived(topArtist && s.secs > 0 ? Math.round((topArtist.secs / s.secs) * 100) : 0);

  const peakHour = $derived(s.byHour.indexOf(Math.max(...s.byHour)));
  const DAYS = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
  const peakDay = $derived(DAYS[s.byDay.indexOf(Math.max(...s.byDay))]);
  const persona = $derived.by(() => {
    const h = peakHour;
    if (h >= 5 && h < 11) return { name: tr('Early bird'), line: tr('Your music starts with the day.'), tone: 'dawn' };
    if (h >= 11 && h < 17) return { name: tr('Daytime groover'), line: tr('Music keeps your day moving.'), tone: 'day' };
    if (h >= 17 && h < 22) return { name: tr('Evening unwinder'), line: tr('Evenings are when you press play.'), tone: 'dusk' };
    return { name: tr('Night owl'), line: tr('Your best listening happens after dark.'), tone: 'night' };
  });
  const hourMax = $derived(Math.max(1, ...s.byHour));

  function hourLabel(h: number): string {
    return new Date(2000, 0, 1, h).toLocaleTimeString(undefined, { hour: 'numeric' });
  }

  function niceDate(k: string): string {
    const [y, m, d] = k.split('-').map(Number);
    return new Date(y, m - 1, d).toLocaleDateString(undefined, { weekday: 'long', month: 'long', day: 'numeric' });
  }

  // Count the big number up when its slide opens.
  let shownMinutes = $state(0);
  $effect(() => {
    if (cur !== 'minutes') return;
    const target = minutes;
    const start = performance.now();
    let raf = 0;
    const step = (now: number) => {
      const p = Math.min(1, (now - start) / 1600);
      shownMinutes = Math.round(target * (1 - Math.pow(1 - p, 3)));
      if (p < 1) raf = requestAnimationFrame(step);
    };
    shownMinutes = 0;
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  });

  const bgArt = $derived(
    cur === 'artist' || cur === 'outro' ? artistArt
    : cur === 'album' ? topAlbum?.item.cover ?? null
    : cur === 'songs' ? topSong?.item.cover ?? null
    : null,
  );
</script>

<div
  use:portal
  class="wr tone-{cur === 'clock' ? persona.tone : cur}"
  role="dialog"
  aria-modal="true"
  aria-label={title}
  tabindex="-1"
>
  {#if bgArt}
    {#key bgArt}
      <div class="wr-art" style="--art: url({JSON.stringify(bgArt)})" aria-hidden="true"></div>
    {/key}
  {/if}
  <div class="wr-blobs" aria-hidden="true"><i></i><i></i><i></i></div>

  <div class="wr-top">
    <div class="wr-bars">
      {#each slides as _, i}
        <span class="wr-bar"><i style="width:{i < idx ? 100 : i === idx ? (last ? 100 : (elapsed / SLIDE_MS) * 100) : 0}%"></i></span>
      {/each}
    </div>
    <button class="wr-x" type="button" onclick={onClose} aria-label={tr('Close')} title="{tr('Close')} (Esc)">
      <Hi icon={Cancel01Icon} size={20} strokeWidth={2} />
    </button>
  </div>

  <!-- svelte-ignore a11y_click_events_have_key_events -->
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div
    class="wr-stage"
    onclick={onTap}
    onpointerdown={() => (held = true)}
    onpointerup={() => (held = false)}
    onpointerleave={() => (held = false)}
  >
    {#key idx}
      <section class="wr-slide">
        {#if cur === 'intro'}
          <p class="wr-kicker">{subtitle}</p>
          <h1 class="wr-huge">{title}</h1>
          <p class="wr-sub">{tr("Let's look back at what you listened to.")}</p>
          <p class="wr-hint">{tr('Tap to continue')}</p>

        {:else if cur === 'minutes'}
          <p class="wr-kicker">{tr('You listened for')}</p>
          <h1 class="wr-num">{shownMinutes.toLocaleString()}</h1>
          <p class="wr-unit">{tr('minutes')}</p>
          <p class="wr-sub">{minutesLine}</p>
          <p class="wr-small">{tr('{plays} plays · {tracks} different songs · {artists} artists', { plays: s.plays.toLocaleString(), tracks: s.tracks.toLocaleString(), artists: s.artists.toLocaleString() })}</p>

        {:else if cur === 'artist' && topArtist}
          <p class="wr-kicker">{tr('Your top artist')}</p>
          <button
            class="wr-portrait"
            type="button"
            disabled={!topArtist.item.id}
            onclick={() => topArtist.item.id && onArtist(topArtist.item.id)}
          >
            <Cover src={artistArt} size={220} round alt="" eager />
          </button>
          <h1 class="wr-big">{topArtist.item.name}</h1>
          <p class="wr-sub">
            {tr('{n} plays', { n: topArtist.plays })} · {fmtListen(topArtist.secs)}
            {#if artistShare >= 5}<br />{tr('{p}% of everything you played', { p: artistShare })}{/if}
          </p>

        {:else if cur === 'songs'}
          <p class="wr-kicker">{tr('Your top songs')}</p>
          <ol class="wr-list">
            {#each s.topTracks.slice(0, 5) as t, i (t.item.id)}
              <li style="--d:{i}">
                <button type="button" onclick={() => onPlay(s.topTracks.map((x) => x.item), i)}>
                  <span class="wr-rank">{i + 1}</span>
                  <Cover src={t.item.cover} videoId={t.item.id} size={i === 0 ? 72 : 52} alt="" />
                  <span class="wr-txt">
                    <b>{t.item.title}</b>
                    <span>{(t.item.artists ?? []).join(', ')}</span>
                  </span>
                  <span class="wr-cnt">{t.plays}×</span>
                </button>
              </li>
            {/each}
          </ol>

        {:else if cur === 'album' && topAlbum}
          <p class="wr-kicker">{tr('The album you kept coming back to')}</p>
          <div class="wr-album"><Cover src={topAlbum.item.cover} size={240} alt="" eager /></div>
          <h1 class="wr-big">{topAlbum.item.name}</h1>
          <p class="wr-sub">{topAlbum.item.artist} · {tr('{n} plays', { n: topAlbum.plays })}</p>

        {:else if cur === 'clock'}
          <p class="wr-kicker">{tr('Your listening personality')}</p>
          <h1 class="wr-big">{persona.name}</h1>
          <p class="wr-sub">{persona.line}</p>
          <div class="wr-clock" aria-hidden="true">
            {#each s.byHour as v, h}
              <i class:peak={h === peakHour} style="--v:{v / hourMax};--d:{h}"></i>
            {/each}
          </div>
          <p class="wr-small">{tr('Peak hour: {h} · Favourite day: {d}', { h: hourLabel(peakHour), d: tr(peakDay) })}</p>

        {:else if cur === 'streak'}
          {#if s.longestStreak > 1}
            <p class="wr-kicker">{tr('Your longest streak')}</p>
            <h1 class="wr-num">{s.longestStreak}</h1>
            <p class="wr-unit">{tr('days in a row')}</p>
            {#if s.currentStreak > 1}
              <p class="wr-sub">{tr("And you're on a {n}-day run right now.", { n: s.currentStreak })}</p>
            {/if}
          {/if}
          {#if s.busiestDay}
            <p class="wr-small">{tr('Biggest day')}: {niceDate(s.busiestDay.date)} · {fmtListen(s.busiestDay.secs)}</p>
          {/if}

        {:else if cur === 'outro'}
          <div class="wr-card">
            <div class="wr-card-h">
              {#if artistArt}<Cover src={artistArt} size={84} round alt="" />{/if}
              <div>
                <p class="wr-kicker">{subtitle}</p>
                <h2>{title}</h2>
              </div>
            </div>
            <div class="wr-card-cols">
              <div>
                <h3>{tr('Top artists')}</h3>
                <ol>{#each s.topArtists.slice(0, 5) as a}<li>{a.item.name}</li>{/each}</ol>
              </div>
              <div>
                <h3>{tr('Top songs')}</h3>
                <ol>{#each s.topTracks.slice(0, 5) as t}<li>{t.item.title}</li>{/each}</ol>
              </div>
            </div>
            <div class="wr-card-kpis">
              <div><b>{minutes.toLocaleString()}</b><span>{tr('minutes')}</span></div>
              <div><b>{s.tracks.toLocaleString()}</b><span>{tr('songs')}</span></div>
              <div><b>{persona.name}</b><span>{tr('personality')}</span></div>
            </div>
          </div>
          <div class="wr-actions">
            {#if s.topTracks.length}
              <button class="wr-btn primary" type="button" onclick={() => { onPlay(s.topTracks.map((x) => x.item), 0); onClose(); }}>{tr('Play your top songs')}</button>
            {/if}
            <button class="wr-btn" type="button" onclick={() => go(0)}>{tr('Watch again')}</button>
          </div>
        {/if}
      </section>
    {/key}
  </div>
</div>

<style>
  .wr {
    position: fixed;
    inset: var(--titlebar, 0px) 0 0 0;
    z-index: 2000;
    overflow: hidden;
    isolation: isolate;
    color: #fff;
    background: #0d0b10;
    --c1: rgb(var(--accent-rgb));
    --c2: #7a3cff;
    --c3: #ff4d6d;
    transition: background 700ms var(--ease);
    animation: wr-open 380ms var(--ease) both;
  }
  .wr.tone-minutes { --c1: #18c29c; --c2: #0f6bff; --c3: #b8ff5a; background: #06120f; }
  .wr.tone-artist  { --c1: #ff7a45; --c2: #ff2e7e; --c3: #ffd166; background: #140a0a; }
  .wr.tone-songs   { --c1: #8b5cf6; --c2: #ec4899; --c3: #22d3ee; background: #0e0816; }
  .wr.tone-album   { --c1: #f59e0b; --c2: #ef4444; --c3: #a3e635; background: #120d06; }
  .wr.tone-dawn    { --c1: #fbbf24; --c2: #fb7185; --c3: #60a5fa; background: #1a1010; }
  .wr.tone-day     { --c1: #38bdf8; --c2: #facc15; --c3: #34d399; background: #07131a; }
  .wr.tone-dusk    { --c1: #f97316; --c2: #a855f7; --c3: #ec4899; background: #140a14; }
  .wr.tone-night   { --c1: #6366f1; --c2: #0ea5e9; --c3: #c084fc; background: #05060f; }
  .wr.tone-streak  { --c1: #ef4444; --c2: #f97316; --c3: #facc15; background: #140606; }
  .wr.tone-outro   { --c3: #22d3ee; }

  @keyframes wr-open { from { opacity: 0; transform: scale(1.02); } }

  .wr-art {
    position: absolute;
    inset: -60px;
    z-index: -2;
    background: var(--art) center / cover no-repeat;
    filter: blur(60px) saturate(1.4) brightness(0.55);
    animation: wr-fade 900ms ease both;
  }
  @keyframes wr-fade { from { opacity: 0; } }

  .wr-blobs { position: absolute; inset: 0; z-index: -1; filter: blur(70px); opacity: 0.75; }
  .wr-blobs i {
    position: absolute;
    width: 46vmax;
    height: 46vmax;
    border-radius: 50%;
    mix-blend-mode: screen;
    transition: background 900ms var(--ease);
    animation: wr-drift 18s ease-in-out infinite alternate;
  }
  .wr-blobs i:nth-child(1) { background: var(--c1); left: -14vmax; top: -16vmax; opacity: 0.55; }
  .wr-blobs i:nth-child(2) { background: var(--c2); right: -16vmax; bottom: -18vmax; opacity: 0.5; animation-duration: 22s; }
  .wr-blobs i:nth-child(3) { background: var(--c3); left: 38%; top: 46%; width: 26vmax; height: 26vmax; opacity: 0.28; animation-duration: 14s; }
  @keyframes wr-drift { to { transform: translate(6vmax, 4vmax) scale(1.12); } }

  .wr-top {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    z-index: 3;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 18px 22px;
  }
  .wr-bars { flex: 1; display: flex; gap: 5px; }
  .wr-bar { flex: 1; height: 3px; border-radius: 3px; background: rgba(255, 255, 255, 0.25); overflow: hidden; }
  .wr-bar i { display: block; height: 100%; background: #fff; }
  .wr-x {
    flex: none;
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    border-radius: 50%;
    border: 1px solid rgba(255, 255, 255, 0.18);
    background: rgba(0, 0, 0, 0.35);
    color: #fff;
    cursor: pointer;
    transition: background 160ms var(--ease);
  }
  .wr-x:focus-visible { outline: 2px solid #fff; outline-offset: 2px; }
  .wr-x:hover { background: rgba(255, 255, 255, 0.2); }

  .wr-stage {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    padding: 70px 28px 40px;
    cursor: pointer;
    user-select: none;
  }
  .wr-slide {
    width: min(720px, 100%);
    display: flex;
    flex-direction: column;
    align-items: center;
    text-align: center;
    gap: 10px;
  }
  .wr-slide > :global(*) { animation: wr-up 700ms var(--ease) both; }
  .wr-slide > :global(:nth-child(2)) { animation-delay: 120ms; }
  .wr-slide > :global(:nth-child(3)) { animation-delay: 260ms; }
  .wr-slide > :global(:nth-child(4)) { animation-delay: 420ms; }
  .wr-slide > :global(:nth-child(5)) { animation-delay: 560ms; }
  @keyframes wr-up { from { opacity: 0; transform: translateY(22px); } }

  .wr-kicker {
    margin: 0;
    font-size: 13px;
    font-weight: 600;
    letter-spacing: 0.14em;
    text-transform: uppercase;
    color: rgba(255, 255, 255, 0.72);
  }
  .wr-huge {
    margin: 6px 0;
    font-size: clamp(44px, 8vw, 96px);
    line-height: 0.95;
    font-weight: 800;
    letter-spacing: -0.03em;
  }
  .wr-big {
    margin: 8px 0 0;
    font-size: clamp(34px, 5.5vw, 64px);
    line-height: 1.02;
    font-weight: 800;
    letter-spacing: -0.02em;
    overflow-wrap: anywhere;
  }
  .wr-num {
    margin: 0;
    font-size: clamp(72px, 15vw, 180px);
    line-height: 0.9;
    font-weight: 800;
    letter-spacing: -0.04em;
    font-variant-numeric: tabular-nums;
    background: linear-gradient(120deg, #fff 20%, var(--c3));
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
  }
  .wr-unit { margin: 0; font-size: 22px; font-weight: 700; }
  .wr-sub { margin: 10px 0 0; font-size: 18px; line-height: 1.45; color: rgba(255, 255, 255, 0.85); }
  .wr-small { margin: 14px 0 0; font-size: 14px; color: rgba(255, 255, 255, 0.65); }
  .wr-hint { margin: 34px 0 0; font-size: 13px; color: rgba(255, 255, 255, 0.5); animation: wr-pulse 2s ease-in-out infinite !important; }
  @keyframes wr-pulse { 50% { opacity: 0.35; } }

  .wr-portrait, .wr-album {
    border: 0;
    padding: 0;
    background: none;
    margin: 14px 0 6px;
    border-radius: 50%;
    box-shadow: 0 24px 70px rgba(0, 0, 0, 0.5), 0 0 0 6px rgba(255, 255, 255, 0.08);
    cursor: pointer;
  }
  .wr-portrait:disabled { cursor: default; }
  .wr-album { border-radius: 14px; overflow: hidden; cursor: default; }
  .wr-album :global(img), .wr-album :global(.ph) { display: block; border-radius: 14px; }

  .wr-list { list-style: none; margin: 14px 0 0; padding: 0; width: min(560px, 100%); display: flex; flex-direction: column; gap: 8px; }
  .wr-list li { animation: wr-up 600ms var(--ease) both; animation-delay: calc(200ms + var(--d) * 110ms); }
  .wr-list button {
    width: 100%;
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 8px 14px 8px 10px;
    border: 0;
    border-radius: 14px;
    background: rgba(255, 255, 255, 0.08);
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background 160ms var(--ease);
  }
  .wr-list button:hover { background: rgba(255, 255, 255, 0.16); }
  .wr-list li:first-child button { background: rgba(255, 255, 255, 0.16); padding: 12px 16px 12px 12px; }
  .wr-list :global(img), .wr-list :global(.ph) { border-radius: 8px; flex: none; }
  .wr-rank { width: 22px; font-size: 18px; font-weight: 800; color: rgba(255, 255, 255, 0.6); text-align: center; flex: none; }
  .wr-txt { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .wr-txt b, .wr-txt span { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .wr-txt b { font-size: 16px; }
  .wr-list li:first-child .wr-txt b { font-size: 20px; }
  .wr-txt span { font-size: 13px; color: rgba(255, 255, 255, 0.65); }
  .wr-cnt { font-weight: 700; color: rgba(255, 255, 255, 0.75); font-variant-numeric: tabular-nums; }

  .wr-clock {
    margin: 26px 0 4px;
    width: min(520px, 100%);
    height: 120px;
    display: flex;
    align-items: flex-end;
    gap: 4px;
  }
  .wr-clock i {
    flex: 1;
    height: calc(6% + var(--v) * 94%);
    border-radius: 4px 4px 2px 2px;
    background: rgba(255, 255, 255, 0.28);
    transform-origin: bottom;
    animation: wr-grow 700ms var(--ease) both;
    animation-delay: calc(300ms + var(--d) * 25ms);
  }
  .wr-clock i.peak { background: #fff; box-shadow: 0 0 18px var(--c3); }
  @keyframes wr-grow { from { transform: scaleY(0); } }

  .wr-card {
    width: min(620px, 100%);
    padding: 26px 28px;
    border-radius: 22px;
    text-align: left;
    background: linear-gradient(140deg, rgba(255, 255, 255, 0.16), rgba(255, 255, 255, 0.05));
    border: 1px solid rgba(255, 255, 255, 0.18);
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.45);
    backdrop-filter: blur(16px);
    cursor: default;
  }
  .wr-card-h { display: flex; align-items: center; gap: 18px; margin-bottom: 22px; }
  .wr-card-h :global(img) { flex: none; box-shadow: 0 0 0 3px rgba(255, 255, 255, 0.2); }
  .wr-card-h h2 { margin: 4px 0 0; font-size: 28px; font-weight: 800; letter-spacing: -0.02em; }
  .wr-card-cols { display: grid; grid-template-columns: 1fr 1fr; gap: 22px; }
  .wr-card-cols h3 { margin: 0 0 8px; font-size: 12px; font-weight: 700; letter-spacing: 0.12em; text-transform: uppercase; color: rgba(255, 255, 255, 0.6); }
  .wr-card-cols ol { margin: 0; padding-left: 20px; display: flex; flex-direction: column; gap: 5px; }
  .wr-card-cols li { font-size: 15px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .wr-card-cols li::marker { color: rgba(255, 255, 255, 0.5); font-weight: 700; }
  .wr-card-kpis { display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; margin-top: 22px; padding-top: 18px; border-top: 1px solid rgba(255, 255, 255, 0.15); }
  .wr-card-kpis div { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .wr-card-kpis b { font-size: 20px; font-weight: 800; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .wr-card-kpis span { font-size: 12px; color: rgba(255, 255, 255, 0.6); }

  .wr-actions { display: flex; gap: 10px; margin-top: 18px; flex-wrap: wrap; justify-content: center; }
  .wr-btn {
    border: 0;
    border-radius: 999px;
    padding: 11px 20px;
    font: inherit;
    font-weight: 700;
    font-size: 14px;
    color: #fff;
    background: rgba(255, 255, 255, 0.14);
    cursor: pointer;
    transition: transform 160ms var(--ease), background 160ms var(--ease);
  }
  .wr-btn:hover { background: rgba(255, 255, 255, 0.24); transform: translateY(-1px); }
  .wr-btn.primary { background: #fff; color: #111; }
  .wr-btn.primary:hover { background: #f1f1f1; }

  @media (prefers-reduced-motion: reduce) {
    .wr, .wr-slide > :global(*), .wr-list li, .wr-clock i, .wr-art, .wr-blobs i { animation: none !important; }
  }
  @media (max-width: 560px) {
    .wr-card-cols { grid-template-columns: 1fr; }
  }
</style>
