<script lang="ts">
  import type { Snippet } from "svelte";

  import { stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { hexagon } from "../lib/comb.ts";
  import Ago from "./Ago.svelte";
  import Badge from "./Badge.svelte";

  let { title, badge, children }: { title: string; badge?: string; children?: Snippet } = $props();

  const RADIUS = 22;
  const WIDTH = Math.sqrt(3) * RADIUS;
  const COLUMNS = 13;
  const ROWS = 5;
  const LIT = [30, 19, 45, 34, 23, 49, 8, 38, 12, 27, 52, 42];

  const spots = Array.from({ length: COLUMNS * ROWS }, (_, index) => {
    const row = Math.floor(index / COLUMNS);
    return {
      x: (index % COLUMNS) * WIDTH + (row % 2 ? WIDTH / 2 : 0) + WIDTH / 2,
      y: row * RADIUS * 1.5 + RADIUS / 2,
      column: index % COLUMNS,
    };
  });
  const lit = $derived(
    new Map(
      (hub.state?.machines ?? []).slice(0, LIT.length).map((machine, index) => [
        LIT[index],
        { tint: hub.looks.get(machine.name)?.tint ?? 1, isOn: !["new", "silent"].includes(stateOf(machine, hub.now)) },
      ]),
    ),
  );
</script>

<header class="head">
  <svg class="field" viewBox="0 0 {COLUMNS * WIDTH} 140" preserveAspectRatio="xMaxYMid slice" aria-hidden="true">
    {#each spots as spot, index (index)}
      {const cell = $derived(lit.get(index))}
      <polygon
        class={cell ? ["lit", `tint-${cell.tint}`, { off: !cell.isOn }] : ""}
        points={hexagon(spot, RADIUS - 2)}
        opacity={cell ? 1 : 0.1 + (0.75 * spot.column) / COLUMNS}
      />
    {/each}
  </svg>
  {#if badge}<Badge name={badge} size="large" />{/if}
  <h1>{title}</h1>
  {@render children?.()}
  <p class={["live", { stopped: hub.lost !== null }]}>
    {hub.lost ? "Lost" : "Live"}
    {#if hub.state}<span>read <Ago at={hub.state.now} /></span>{/if}
  </p>
</header>
