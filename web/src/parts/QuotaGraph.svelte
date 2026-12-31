<script lang="ts">
  import { percent } from "../lib/fleet.ts";
  import { projection, series, type View } from "../lib/limits.ts";
  import type { Course, QuotaWindow } from "../lib/types.ts";

  let { points, end, hours, window, view, stale, readAt, name }: {
    points: Course["points"]; end: number; hours: number; window: QuotaWindow;
    view: View; stale: boolean; readAt: number; name: string;
  } = $props();

  const uid = $props.id();
  let pointer = $state<number | null>(null);
  const drain = $derived(view === "drain");
  const span = $derived(hours * 3600);
  const steps = $derived(drain ? Math.min(hours, 96) : 192);
  const values = $derived(series(points, end - span, end, view, steps));
  const high = $derived(drain ? Math.max(.01, Math.ceil(Math.max(...values.map((v) => v ?? 0)) * 100) / 100) : 1);
  const future = $derived(stale || drain ? null : projection(window));
  const ahead = $derived(future && readAt + future.after > end ? Math.min(span / 2, readAt + future.reset - end) : 0);
  const width = $derived(1000 * span / (span + Math.max(0, ahead)));
  const x = (n: number) => (n + 1) * width / steps;
  const y = (v: number) => Math.min(100, Math.max(0, 100 - 100 * v / high));
  const amount = (v: number) => drain ? (v * 100).toFixed(1) + "%/h" : percent(v);
  const date = (at: number) => new Date(at * 1000).toLocaleString("en-GB", { weekday: "short", hour: "2-digit", minute: "2-digit" });
  const path = $derived.by(() => {
    let line = "", area = "", left = 0;
    for (const [i, value] of values.entries()) {
      if (value == null) continue;
      const start = values[i - 1] == null;
      if (start) left = x(i - 1);
      const part = start ? "M" + left + " " + y(value) + "H" + x(i) : "V" + y(value) + "H" + x(i);
      line += part;
      area += part;
      if (values[i + 1] == null) area += "V100H" + left + "Z";
    }
    return { line, area };
  });
  const next = $derived.by(() => {
    if (!future || ahead <= 0 || window.fraction === null) return null;
    const elapsed = Math.max(0, end - readAt);
    if (elapsed >= future.after) return null;
    const project = (seconds: number) => {
      const used = window.fraction! + (future.used - window.fraction!) * Math.min(1, seconds / future.after);
      return view === "left" ? 1 - used : used;
    };
    return { from: y(project(elapsed)), to: y(project(elapsed + ahead)),
      right: width + (1000 - width) * Math.min(1, (future.after - elapsed) / ahead), empty: future.used >= 1 };
  });
  const index = $derived(pointer == null ? null : Math.max(0, Math.min(steps - 1, Math.floor(pointer * steps))));
  const inspect = (event: PointerEvent & { currentTarget: HTMLElement }) => {
    const box = event.currentTarget.getBoundingClientRect();
    const fraction = (event.clientX - box.left) / box.width * 1000 / width;
    pointer = fraction <= 1 ? fraction : null;
  };
</script>

{#if path.line}
  <figure onpointermove={inspect} onpointerleave={() => pointer = null}>
    <div class="guide"><span>{amount(high)}</span>
      {#if index !== null}
        <b>{date(end - span + span * (index + 1) / steps)} · {values[index] == null ? "No reading" : amount(values[index]!)}</b>
      {:else if next}<span>Forecast</span>{/if}
    </div>
    <div class="plot" style:--recorded={width / 10 + "%"}>
      <svg viewBox="0 0 1000 100" preserveAspectRatio="none" role="img" aria-label="{name} over {hours} hours, peak {amount(Math.max(...values.map((v) => v ?? 0)))}">
        <defs>
          <linearGradient id={uid} x1="0" x2="0" y1="0" y2="1">
            <stop stop-color="currentColor" stop-opacity=".31" />
            <stop offset="1" stop-color="currentColor" stop-opacity=".035" />
          </linearGradient>
        </defs>
        {#each [0,25,50,75,100] as pos}<path class="grid" d="M0 {pos}H1000" />{/each}
        {#if drain}
          {#each values as value, i}
            {#if value != null}<rect x={x(i-1)+1} width={width/steps-2} y={y(value)} height={100-y(value)} />{/if}
          {/each}
        {:else}
          <path class="area" d={path.area} fill="url(#{uid})" />
          <path class="curve" d={path.line} />
          {#if next}
            <path class="boundary" d="M{width} 0V100" />
            <path class={["curve", "estimate", { empty: next.empty }]} d="M{width} {next.from}L{next.right} {next.to}" />
          {/if}
        {/if}
        {#if index !== null}<path class="boundary" d="M{x(index)} 0V100" />{/if}
      </svg>
      <input type="range" min="0" max={steps-1} aria-label="Inspect {name}" value={index ?? steps-1}
        aria-valuetext={index == null ? "Latest" : date(end - span + span * (index+1) / steps) + ", " + (values[index] == null ? "No reading" : amount(values[index]!))}
        oninput={(e) => pointer = (e.currentTarget.valueAsNumber + .5) / steps} onblur={() => pointer = null} />
    </div>
    <div class="guide"><span>{hours > 24 ? hours / 24 + "d" : hours + "h"} ago</span>
      {#if next}<span style:left={width / 10 + "%"} class="now">Now</span>{#if ahead >= span * .18}<span>+{Math.round(ahead / 3600)}h</span>{/if}
      {:else}<span>Now</span>{/if}
    </div>
  </figure>
{:else}
  <p class="none">No {drain ? "usage rate" : "history"} recorded in this range.</p>
{/if}

<style>
  figure { min-width: 0; color: var(--tint); cursor: crosshair; }
  .plot { position: relative; }
  svg { display: block; width: 100%; height: 7.5rem; overflow: visible; }
  path { vector-effect: non-scaling-stroke; }
  rect { fill: currentColor; }
  .grid { stroke: var(--edge); }
  @media (prefers-reduced-motion: no-preference) {
    .curve, .area { transition: d .32s ease-out; }
  }
  .curve { fill: none; stroke: currentColor; stroke-width: 1.8; }
  .boundary { stroke: var(--soft); }
  .estimate { stroke-dasharray: 4 4; }
  .empty { stroke: var(--alarm); }
  .guide { position: relative; display: flex; justify-content: space-between; font-size: .8rem; color: var(--soft); padding-block: .4rem; }
  .guide b { color: var(--ink); }
  .now { position: absolute; transform: translateX(-50%); }
  input { opacity: 0; position: absolute; inset: 0; width: var(--recorded); height: 100%; cursor: crosshair; }
  .plot:has(:focus-visible) { outline: 2px solid var(--ink); }
</style>
