<script lang="ts">
  import { GLYPHS } from "../lib/look.ts";
  import { hub } from "../lib/hub.svelte.ts";

  let { name, size = "small" }: { name: string; size?: "small" | "large" } = $props();

  const look = $derived(hub.looks.get(name) ?? { tint: 1, glyph: "tower" });
</script>

<svg class={["badge", size, `tint-${look.tint}`]} viewBox="0 0 48 48" aria-hidden="true">
  <path class="rim" d="M24 2 43 13v22L24 46 5 35V13z" />
  <path class="ring" d="M24 7.5 38.3 15.7v16.6L24 40.5 9.7 32.3V15.7z" />
  <path class="glyph" transform="translate(12 12)" d={GLYPHS[look.glyph]?.path} />
</svg>
