<script lang="ts" module>
  const spots = [5, 6, 7, 6, 7, 8, 7, 6, 5, 4, 3].flatMap((height, col) =>
    Array.from({ length: height }, (_, row) => {
      const x = 152 + (col - 5) * 24.75;
      const y = 90 + (row - (height - 1) / 2) * 16.2;
      return { x, y, distance: Math.hypot(x - 117, (y - 85) * 2) };
    }),
  ).sort((a, b) => a.distance - b.distance);
  const kinds = ["used", "promised", "other", "free"] as const;
</script>

<script lang="ts">
  import { share, size } from "../lib/comb.ts";
  import { fleetMemory, type summary } from "../lib/comparison.ts";
  import Icon from "./Icon.svelte";

  let { fleet, now }: { fleet: ReturnType<typeof summary>; now: number } = $props();
  const id = $props.id();
  const memory = $derived(fleetMemory(fleet.current, now));
  let expanded = $state(false);
  const amount = $derived(size(fleet.free).split(" "));
  const description = $derived(memory ? `Fleet RAM by share. Jobs use ${size(memory.used)}, promised ${size(memory.promised)}, other use and reserves ${size(memory.other)}, free for jobs ${size(memory.free)}.` : "");
  const cells = $derived.by(() => {
    const values = memory;
    if (!values?.total) return [];
    const counts = share(kinds.map(kind => ({ bytes: values[kind] })), spots.length);
    const colors = kinds.flatMap((kind, index) => Array(counts[index]).fill(kind));
    return spots.map(({ x, y, distance }, index) => {
      const kind = colors[index];
      const h = kind === "used" ? Math.max(9, 23 - distance * .21) : kind === "free" ? 4 : 7;
      return { x, y, h, kind };
    }).sort((a, b) => a.y - b.y);
  });
</script>

<section aria-label="Fleet capacity">
  <div>
    <h2>Free for jobs</h2>
    <p class="capacity">
      <strong>{amount[0]} <span>{amount[1]}</span></strong>
      {#if memory}of {size(memory.total)}{:else}<span class="error">RAM breakdown unavailable</span>{/if}
    </p>
    <ul>
      <li><Icon name="machines" /><b>{fleet.ready}</b> {fleet.ready === 1 ? "worker" : "workers"} ready</li>
      <li><Icon name="play" /><b>{fleet.running}</b> running</li>
      <li><Icon name="clock" /><b>{fleet.waiting}</b> waiting</li>
    </ul>
    <p>{fleet.threads} CPU threads{#if fleet.ready} · Largest job by RAM {size(fleet.largest)}{/if}</p>
  </div>
  {#if memory?.total}
    <figure>
      <svg viewBox="0 0 304 170" role="img" aria-label={description}>
        <title>{description}</title>
        <defs>
          <linearGradient id="{id}-shine" x2=".35" y2="1">
            <stop stop-color="white" stop-opacity=".48" /><stop offset="1" stop-color="white" stop-opacity="0" />
          </linearGradient>
          <path id="{id}-hex" d="M15.5 0 7.75 7.53 -7.75 7.53 -15.5 0 -7.75 -7.53 7.75 -7.53Z" />
        </defs>
        <g transform="rotate(-8,152,90)">
          {#each cells as { x, y, h, kind }}
            <g class={kind} transform="translate({x},{y-h})">
              <path d="M-15.5 0 0 4 15.5 0v{h}l-7.75 7.53h-15.5l-7.75 -7.53Z" fill="color-mix(in srgb, currentColor 68%, #171a28)" />
              <path d="M7.75 7.53 15.5 0v{h}l-7.75 7.53Z" fill="#06091b" opacity=".23" />
              <use href="#{id}-hex" fill="currentColor" stroke="var(--rim)" stroke-width=".85" />
              <use href="#{id}-hex" fill="url(#{id}-shine)" opacity="var(--shine)" />
            </g>
          {/each}
        </g>
      </svg>
      <figcaption>
        <button aria-expanded={expanded} onclick={() => expanded = !expanded}>Fleet RAM by share</button>
      </figcaption>
    </figure>
  {/if}
</section>

{#if expanded && memory?.total}
  <dl aria-label="Fleet RAM by share">
    <div><dt>Used by jobs</dt><dd>{size(memory.used)}</dd></div>
    <div><dt>Promised to jobs</dt><dd>{size(memory.promised)}</dd></div>
    <div><dt>Other use and reserves</dt><dd>{size(memory.other)}</dd></div>
    <div><dt>Free for jobs</dt><dd>{size(memory.free)}</dd></div>
  </dl>
{/if}

<style>
  section { display: flex; justify-content: space-between; align-items: center; gap: 1rem; margin-block: 0 1rem; color: var(--soft); }
  h2 { font-size: 1rem; font-weight: 500; letter-spacing: 0; }
  p { margin: 0; font-size: .91rem; }
  .capacity { display: flex; align-items: baseline; gap: .75rem; flex-wrap: wrap; margin-block: .35rem 1rem; font-size: 1rem; }
  strong { font-size: clamp(3rem, 5vw, 4.4rem); line-height: 1.06; letter-spacing: -.06em; color: var(--ink); }
  strong span { font-size: .5em; letter-spacing: -.03em; margin-left: -.18em; }
  ul, li { display: flex; align-items: center; }
  ul { padding: 0; margin: 0 0 .45rem; flex-wrap: wrap; gap: .35rem 1.45rem; }
  li { gap: .36rem; font-size: .95rem; }
  b { color: var(--ink); font-size: 1.1rem; }
  li:first-child :global(.icon) { color: var(--good); }
  li:nth-child(2) :global(.icon) { color: var(--honey-ink); }
  figure { margin: 0; width: min(41%, 22rem); flex: none; position: relative; }
  figcaption { position: absolute; right: 5%; bottom: .1rem; font-size: .79rem; }
  button { background: transparent; padding: .2rem 0; text-decoration: underline dotted; text-underline-offset: .25em; }
  button:is(:hover, [aria-expanded=true]) { color: var(--ink); }
  dl { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 10rem), 1fr)); gap: .6rem; padding: .85rem 1rem; margin-bottom: 1rem; border-radius: var(--round); background: var(--panel); }
  dt { color: var(--soft); font-size: .9rem; }
  dd { font-weight: 600; }
  svg { display: block; width: 100%; filter: drop-shadow(0 6px 6px #0001); }
  .used { color: var(--honey); --rim: color-mix(in srgb, white 50%, currentColor); --shine: 1; filter: drop-shadow(0 0 7px color-mix(in srgb, currentColor 56%, transparent)); }
  .promised { color: var(--glint); --rim: var(--honey); --shine: .25; }
  .other { color: var(--other); --rim: var(--held-4); --shine: .4; }
  .free { color: var(--free); --rim: var(--free); --shine: .08; }
  @media (43rem <= width < 61rem) {
    figcaption { bottom: -.5rem; }
  }
  @media (width < 43rem) {
    section { position: relative; margin-top: 1rem; }
    figcaption { position: static; text-align: center; font-size: .74rem; }
    figure { position: absolute; top: -.5rem; right: 0; width: min(37%, 9rem); }
    .capacity { display: block; min-height: min(22vw, 6rem); width: 63%; font-size: .9rem; }
    strong { display: block; font-size: clamp(2.2rem, 10vw, 3rem); }
    ul { column-gap: .9rem; }
  }
</style>
