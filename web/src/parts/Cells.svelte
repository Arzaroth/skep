<script lang="ts">
  import { hexagon } from "../lib/comb.ts";

  let { cells }: { cells: { look: string; isOn: boolean }[] } = $props();

  const points = hexagon({ x: 10, y: 11.5 }, 10.5);
</script>

{#each cells as { look, isOn }}
  <svg class={["cell", look, { off: !isOn }]} viewBox="0 0 20 23" aria-hidden="true"><polygon {points} /></svg>
{/each}
