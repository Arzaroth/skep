<script lang="ts">
  import { untrack } from "svelte";

  import { highest } from "../lib/chart.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import Chart from "./Chart.svelte";
  import Hours from "./Hours.svelte";

  let { name }: { name: string } = $props();

  $effect(() => {
    void [hub.state, hub.hours, name];
    untrack(() => hub.loadHistory(name));
  });

  const past = $derived(hub.past(name));
  const history = $derived(past?.history);
  const points = $derived(history?.points ?? []);
  const lines = $derived(
    ([["ram", "RAM"], ["processor", "Processor"], ["vram", "GPU memory"]] as const)
      .map(([look, label]) => ({ name: label, look, values: points.map((point) => point?.[look] ?? null) }))
      .filter(({ look, values }) => look !== "vram" || (highest(values) ?? 0) > 0),
  );
</script>

<div class="block past">
  <div class="over"><h2>Load</h2><Hours /></div>
  {#if past?.lost}<p class="error" role="status">{past.lost}. {history ? "This chart is old." : ""}</p>{/if}
  {#if !history}
    {#if !past}<p class="none">Reading.</p>{/if}
  {:else if points.every((point) => point === null)}
    <p class="none">Nothing was recorded in this time.</p>
  {:else}
    <Chart {lines} start={history.start} end={history.end} what={name} />
  {/if}
</div>
