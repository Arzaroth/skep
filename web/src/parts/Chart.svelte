<script lang="ts">
  import { ends, HEIGHT, highest, trace, WIDTH, type Line } from "../lib/chart.ts";
  import { span } from "../lib/comb.ts";
  import { percent } from "../lib/fleet.ts";
  import Area from "./Area.svelte";
  import Badge from "./Badge.svelte";

  interface Props {
    lines: Line[];
    start: number;
    end: number;
    what: string;
  }
  let { lines, start, end, what }: Props = $props();

  const GAP = 0.11;

  let at = $state<number | null>(null);

  const count = $derived(Math.max(0, ...lines.map(({ values }) => values.length)));
  const index = $derived(at === null ? null : Math.round(at * (count - 1)));
  const x = $derived(index === null ? 0 : (index / Math.max(1, count - 1)) * WIDTH);
  const when = $derived.by(() => {
    if (index === null) return "Highest";
    const moment = start + ((index + 0.5) / count) * (end - start);
    const day = end - start > 86400 ? ({ weekday: "short", day: "numeric", month: "short" } as const) : {};
    return new Date(moment * 1000).toLocaleString("en-GB", { ...day, hour: "2-digit", minute: "2-digit" });
  });
  const shown = ({ values }: Line) => {
    const value = index === null ? highest(values) : (values[index] ?? null);
    return value === null ? "none" : percent(value);
  };

  function point(event: PointerEvent & { currentTarget: SVGSVGElement }) {
    const area = event.currentTarget.getBoundingClientRect();
    at = Math.min(1, Math.max(0, (event.clientX - area.left) / area.width));
  }
</script>

<ul class="legend">
  <li><span class="when">{when}</span></li>
  {#each lines as line (line.name)}<li>{#if line.isMachine}<Badge name={line.name} />{:else}<i class={line.look}></i>{/if}{line.name} <b>{shown(line)}</b></li>{/each}
</ul>
<div class={["chart", { named: lines.some(({ isMachine }) => isMachine) }]}>
  <svg
    viewBox="0 0 {WIDTH} {HEIGHT}"
    preserveAspectRatio="none"
    role="img"
    aria-label="{what}: {lines.map(({ name, values }) => `${name} up to ${percent(highest(values) ?? 0)}`).join(', ')}"
    onpointermove={point}
    onpointerleave={() => (at = null)}
  >
    {#each [0, 0.5, 1] as part}
      <line class="grid" x1="0" x2={WIDTH} y1={part * HEIGHT} y2={part * HEIGHT} />
    {/each}
    {#if lines.length <= 3}
      {#each lines as line (line.name)}<Area look={line.look} values={line.values} />{/each}
    {/if}
    {#each lines as line (line.name)}<path class={line.look} d={trace(line.values)} />{/each}
    {#if index !== null}<line class="marker" x1={x} x2={x} y1="0" y2={HEIGHT} />{/if}
  </svg>
  {#each ends(lines.filter(({ isMachine }) => isMachine), GAP) as { name, at } (name)}
    <div class="end" style:top="{at * 100}%"><Badge {name} /></div>
  {/each}
  <span>100%</span><span>50%</span><span>0</span>
</div>
<p class="axis"><span>{span(end - start)} ago</span><span>now</span></p>
