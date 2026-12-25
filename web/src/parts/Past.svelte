<script lang="ts">
  import { untrack } from "svelte";

  import { line, span, type Series } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Point } from "../lib/types.ts";

  const RANGES: [number, string][] = [[1, "Hour"], [24, "Day"], [168, "Week"], [720, "Month"]];
  const SERIES: [Series, string][] = [["ram", "RAM"], ["processor", "Processor"], ["vram", "GPU memory"]];
  const WIDTH = 600;
  const HEIGHT = 120;

  let { name }: { name: string } = $props();

  let at = $state<number | null>(null);

  $effect(() => {
    void [hub.state, hub.hours, name];
    untrack(() => hub.loadHistory(name));
  });

  const past = $derived(hub.past(name));
  const history = $derived(past?.history);
  const points = $derived(history?.points ?? []);
  const known = $derived(points.filter((point): point is Point => point !== null));
  const highest = (key: Series) => Math.max(...known.map((point) => point[key]));
  const percent = (value: number) => `${Math.round(value * 100)}%`;
  const shown = $derived(SERIES.filter(([key]) => key !== "vram" || highest("vram") > 0));
  const index = $derived(at === null ? null : Math.round(at * (points.length - 1)));
  const x = $derived(index === null ? 0 : (index / Math.max(1, points.length - 1)) * WIDTH);
  const when = $derived.by(() => {
    if (index === null || !history) return "whole time";
    const moment = history.start + ((index + 0.5) / points.length) * (history.end - history.start);
    const day = hub.hours > 24 ? ({ weekday: "short", day: "numeric", month: "short" } as const) : {};
    return new Date(moment * 1000).toLocaleString("en-GB", { ...day, hour: "2-digit", minute: "2-digit" });
  });

  function value(key: Series): string {
    if (index === null) return percent(highest(key));
    const point = points[index];
    return point ? percent(point[key]) : "none";
  }

  function point(event: PointerEvent & { currentTarget: SVGSVGElement }) {
    const area = event.currentTarget.getBoundingClientRect();
    at = Math.min(1, Math.max(0, (event.clientX - area.left) / area.width));
  }
</script>

<div class="past">
  <div class="over">
    <h2>Highest use</h2>
    <div class="ranges" role="group" aria-label="Time shown">
      {#each RANGES as [hours, label] (hours)}
        <button aria-pressed={hours === hub.hours} onclick={() => (hub.hours = hours)}>{label}</button>
      {/each}
    </div>
  </div>
  {#if past?.lost}<p class="error" role="status">{past.lost}. {history ? "This chart is old." : ""}</p>{/if}
  {#if !history}
    {#if !past}<p class="none">Reading.</p>{/if}
  {:else if known.length === 0}
    <p class="none">Nothing was recorded in this time.</p>
  {:else}
    <ul class="legend">
      <li><span class="when">{when}</span></li>
      {#each shown as [key, label] (key)}<li><i class={key}></i>{label} <b>{value(key)}</b></li>{/each}
    </ul>
    <div class="chart">
      <svg
        viewBox="0 0 {WIDTH} {HEIGHT}"
        preserveAspectRatio="none"
        role="img"
        aria-label={shown.map(([key, label]) => `${label} up to ${percent(highest(key))}`).join(", ")}
        onpointermove={point}
        onpointerleave={() => (at = null)}
      >
        {#each [0, 0.5, 1] as part}
          <line class="grid" x1="0" x2={WIDTH} y1={part * HEIGHT} y2={part * HEIGHT} />
        {/each}
        {#each shown as [key] (key)}<path class={key} d={line(points, key, WIDTH, HEIGHT)} />{/each}
        {#if index !== null}<line class="marker" x1={x} x2={x} y1="0" y2={HEIGHT} />{/if}
      </svg>
      <span>100%</span><span>50%</span><span>0</span>
    </div>
    <p class="axis"><span>{span(history.end - history.start)} ago</span><span>now</span></p>
  {/if}
</div>
