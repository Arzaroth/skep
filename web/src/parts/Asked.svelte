<script lang="ts">
  import { askedCells, fieldHeight, fieldWidth, hexagon, places, size } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";

  const WIDEST = 16;
  const PIXELS = 0.6;

  let { used, asked, look = "job" }: { used: number; asked: number; look?: "job" | "killed" | "spent" | "waiting" } = $props();

  const cells = $derived(askedCells(used, asked, hub.cell));
  const rows = $derived(Math.max(2, Math.ceil(cells.all / WIDEST)));
  const field = $derived(places(cells.all, rows));
  const width = $derived(fieldWidth(field.columns));
</script>

<span class="asked">
  <svg
    class={look}
    viewBox="0 0 {width.toFixed(1)} {fieldHeight(rows)}"
    width={(width * PIXELS).toFixed(1)}
    height={fieldHeight(rows) * PIXELS}
    aria-hidden="true"
  >
    {#each field.spots as spot, index (index)}
      <polygon class={{ unused: index >= cells.used }} points={hexagon(spot, 8.2)} />
    {/each}
  </svg>
  <span>{#if look !== "waiting"}<b>{size(used)}</b>{" of "}{/if}{size(asked)}</span>
</span>
