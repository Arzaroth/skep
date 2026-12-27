<script lang="ts">
  import { GLYPHS } from "../lib/look.ts";
  import { hub } from "../lib/hub.svelte.ts";

  let { name, size = "small" }: { name: string; size?: "small" | "large" } = $props();

  const look = $derived(hub.looks.get(name) ?? { tint: 1, glyph: "tower" });
</script>

<svg class={["badge", size, `tint-${look.tint}`]} viewBox="0 0 48 48" aria-hidden="true">
  <path class="rim" d="M24 1 44 12.5v23L24 47 4 35.5v-23z" />
  <path class="glyph" transform="translate(10.8 10.8) scale(1.1)" d={GLYPHS[look.glyph]?.path} />
</svg>
