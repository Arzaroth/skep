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
