<script lang="ts">
  import Device from "./Device.svelte";
  import { GLYPHS } from "../lib/look.ts";
  import { hub } from "../lib/hub.svelte.ts";

  let { name, size = "small" }: { name: string; size?: "small" | "large" } = $props();

  const glyph = $derived(hub.symbols.get(name)?.glyph ?? "tower");
  const look = $derived(hub.looks.get(name) ?? { tint: 1, glyph: "tower" });
</script>

{#if size === "large"}
  <Device {glyph} tint={look.tint} />
{:else}
  <svg class={["badge", `tint-${look.tint}`]} viewBox="0 0 48 48" aria-hidden="true">
    <path class="rim" d="M24 1 44 12.5v23L24 47 4 35.5v-23z" />
    <path class="glyph" transform="translate(10.8 10.8) scale(1.1)" d={GLYPHS[glyph]?.path} />
  </svg>
{/if}
