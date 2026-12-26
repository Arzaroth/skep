<script lang="ts">
  import { untrack } from "svelte";

  import { highest } from "../lib/chart.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Chart from "./Chart.svelte";
  import Choice from "./Choice.svelte";
  import Hours from "./Hours.svelte";

  const SERIES = [["ram", "RAM"], ["processor", "Processor"], ["vram", "GPU memory"]] as const;

  let { machines }: { machines: Machine[] } = $props();

  let series = $state<(typeof SERIES)[number][0]>("ram");

  $effect(() => {
    void [hub.state, hub.hours];
    untrack(() => machines.forEach(({ name }) => hub.loadHistory(name)));
  });

  const pasts = $derived(machines.map(({ name }) => ({ name, past: hub.past(name) })));
  const known = $derived(pasts.flatMap(({ name, past }) => (past?.history ? [{ name, history: past.history }] : [])));
  const lines = $derived(
    known.map(({ name, history }) => ({
      name,
      isMachine: true,
      look: `tint-${hub.looks.get(name)?.tint ?? 1}`,
      values: history.points.map((point) => point?.[series] ?? null),
    })),
  );
  const lost = $derived(pasts.flatMap(({ name, past }) => (past?.lost ? [`${name}: ${past.lost}.`] : [])));
</script>

<div class="block">
  <div class="over">
    <h2>Load</h2>
    <Choice label="What is shown" options={SERIES} bind:value={series} />
    <Hours />
  </div>
  {#each lost as text}<p class="error" role="status">{text}</p>{/each}
  {#if known[0]}
    {#if lines.every(({ values }) => highest(values) === null)}
      <p class="none">Nothing was recorded in this time.</p>
    {:else}
      <Chart {lines} start={known[0].history.start} end={known[0].history.end} what="Load" />
    {/if}
  {:else if !lost.length}
    <p class="none">Reading.</p>
  {/if}
</div>
