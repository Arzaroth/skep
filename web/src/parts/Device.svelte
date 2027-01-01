<script lang="ts">
  import { GLYPHS } from "../lib/look.ts";

  let { glyph, tint }: { glyph: string; tint: number } = $props();
  const id = $props.id();
</script>

<svg class="device tint-{tint}" viewBox="0 0 80 78" aria-hidden="true">
  <defs>
    <linearGradient id="{id}-lid" x2="1" y2="1">
      <stop stop-color="#c1d0e6" /><stop offset="1" stop-color="#546483" />
    </linearGradient>
    <linearGradient id="{id}-front" x2="0" y2="1">
      <stop stop-color="#566781" /><stop offset="1" stop-color="#1d273d" />
    </linearGradient>
    <linearGradient id="{id}-side" x2="0" y2="1">
      <stop stop-color="#293856" /><stop offset="1" stop-color="#111725" />
    </linearGradient>
    <linearGradient id="{id}-screen" x2="1" y2="1">
      <stop stop-color="currentColor"/><stop offset="1" stop-color="#18243d" />
    </linearGradient>
  </defs>
  <ellipse cx="40" cy="63" rx="31" ry="8" fill="#030b1d" opacity=".23"/>
  {#snippet light(x: number, y: number)}
    <circle cx={x} cy={y} r="4" fill="currentColor" opacity=".25" />
    <circle cx={x} cy={y} r="1.8" fill="currentColor" />
  {/snippet}
  {#snippet slab(y: number, w: number, d: number, h: number)}
    <g transform="translate(40,{y})">
      <path d="M-{w} 0 0 {d}v{h}l-{w} -{d}Z" fill="url(#{id}-front)" />
      <path d="M{w} 0 0 {d}v{h}l{w} -{d}Z" fill="url(#{id}-side)" />
      <path d="M-{w} 0 0 -{d} {w} 0 0 {d}Z" fill="url(#{id}-lid)" stroke="#d1dcfa" stroke-width=".7" stroke-opacity=".6" />
    </g>
  {/snippet}
  {#if glyph === "rack"}
    {#each [46, 32, 18] as y}
      {@render slab(y, 30, 13.5, 11)}
      <g transform="translate(0,{y})" stroke-width="2">
        <path d="M13 5 37 16" stroke="#101829" stroke-width="4" />
        <path d="M44 15 63 6.5" stroke="currentColor" />
        <path d="M14 5 36 15" stroke="#687998" stroke-dasharray="1 2" />
        {@render light(66, 6)}
      </g>
    {/each}
  {:else if glyph === "vm"}
    {@render slab(51, 30, 13, 6)}
    <path d="M12 43 40 56 68 43M40 56v6" stroke="currentColor" fill="none" stroke-width="2" />
    <path d="M22 44a11 11 0 0 1-1-22 17 17 0 0 1 32-2 12 12 0 1 1 4 24Z" fill="url(#{id}-front)" stroke="#b2c6e8" stroke-width="1.8" />
    <path d="m27 30 13-7 13 7v14l-13 7-13-7Z" fill="url(#{id}-screen)" stroke="currentColor" stroke-width="1.6" />
    <path d="m27 30 13 7 13-7M40 37v14" stroke="#e1eeff" fill="none" stroke-width="1.6"/>
  {:else if glyph === "nas"}
    {@render slab(21, 31, 14, 33)}
    {#each [0, 1, 2] as i}
      <g transform="translate({12+9*i} {26+4*i}) skewY(24)">
        <rect width="7" height="27" rx="1" fill="#121c2c" />
        <path d="M2 4h3" stroke="currentColor" stroke-width="2" />
        <path d="M2 9h3v14H2z" fill="#566780" />
      </g>
    {/each}
    <path d="M47 42l18-8m-18 12 18-8m-18 12 18-8" stroke="#0a1120" stroke-width="2" />
    {@render light(64, 30)}
  {:else if glyph === "pi"}
    <path d="m5 39 40-20 30 16v6L35 62 5 46Z" fill="#124b49" />
    <path d="m5 39 40-20 30 16-40 21Z" fill="#23947b" stroke="#7ee8cf" />
    <path d="M10 38 43 22" stroke="#152240" stroke-width="5" />
    <path d="M10 36 43 20" stroke="#ffd286" stroke-width="3" stroke-dasharray="2 2" />
    <path d="m24 38 14-7 11 6-14 7Z" fill="#13243a" stroke="#87c7b5" />
    {#each [0, 1, 2] as i}
      <g transform="translate({39+12*i} {44-6*i})">
        <path d="m0 0 10-5 5 3v9L5 12l-5-3Z" fill="url(#{id}-lid)" />
        <path d="M6 4l8-4v5L6 9Z" fill="#182339" />
      </g>
    {/each}
    {@render light(22, 46)}
  {:else if glyph === "workstation"}
    {@render slab(18, 30, 13, 37)}
    <g transform="translate(12 23) skewY(23)">
      <rect width="25" height="31" rx="2" fill="#0d1930" stroke="#8193ad" />
      {#each [9, 22] as y}
        <circle cx="12" cy={y} r="5.6" stroke="currentColor" fill="url(#{id}-screen)" stroke-width="1.6" />
        <circle cx="12" cy={y} r="2" fill="#202c42" />
      {/each}
    </g>
    {#each [0, 1, 2] as i}
      <path d="M44 {42+i*8}l23-10" stroke="currentColor" stroke-width="2.4" />
    {/each}
    {@render light(64, 26)}
  {:else if glyph === "macbook"}
    <path d="M12 9 65 21 62 53 10 41Z" fill="#162137" stroke="#c1d0e6" stroke-width="2" />
    <path d="M15 13 62 24 60 49 13 39Z" fill="url(#{id}-screen)" />
    <path d="M15 38q6-19 18-9t27-1" fill="none" stroke="currentColor" stroke-width="3" />
    <path d="M10 41 62 53 48 67 0 55Z" fill="url(#{id}-lid)" />
    <path d="M0 55 48 67 62 53v3L48 70 0 58Z" fill="#7486a1" />
    <path d="M12 44 56 54 48 60 6 50Z" fill="#22314e" />
    <path d="M20 55l14 3-4 3-14-3Z" fill="#60728c" />
  {:else if glyph === "mini"}
    {@render slab(34, 32, 16, 18)}
    <path d="M12 46 36 58" stroke="#17263d" stroke-width="2" />
    <path d="M43 54 68 42" stroke="currentColor" stroke-width="1.5" />
    <path d="M33 34 40 30 47 34 40 38Z" fill="#3b4662" />
    {@render light(61, 53)}
  {:else if glyph === "laptop"}
    <path d="M14 14 57 26 60 54 18 43Z" fill="#313d55" stroke="#a6b8da" stroke-width="1.6"/>
    <path d="M17 17 54 27 57 50 20 41Z" fill="url(#{id}-screen)" />
    <path d="M18 43 60 54 43 67 2 55Z" fill="#8999b7" />
    <path d="M2 55 43 67 60 54v4L43 71 2 59Z" fill="#475772" />
    <path d="M20 46 55 55 46 61 11 52Z" fill="#27314a" />
    <path d="m23 26 6 5-5 2m9 1 8 2" stroke="#def0ff" fill="none" stroke-width="1.6"/>
  {:else}
    {@render slab(15, 23, 10.5, 45)}
    {#if glyph === "tower"}
      {#each [0, 1, 2, 3, 4, 5] as i}
        <path d="M{20+i*3} {21+i*1.35}v35" stroke="#161f31" stroke-width="1.5" />
      {/each}
    {:else}
      <path transform="matrix(.82 .37 0 .92 19 29)" d={GLYPHS[glyph]?.path} stroke="currentColor" fill="none" stroke-width="2.1" />
    {/if}
    <path d="M43 28v38M24 14 39 8" stroke="currentColor" stroke-width="1.7" />
    <path d="M48 31l11-5M48 36l11-5" stroke="#060d1b" stroke-width="2.6" />
    {@render light(56, 21)}
  {/if}
</svg>

<style>
  .device { width: 3.8rem; height: 3.8rem; flex: none; color: color-mix(in srgb, var(--tint) 78%, white); }
  @media (width < 48rem) { .device { width: 3.1rem; height: 3.1rem; } }
</style>
