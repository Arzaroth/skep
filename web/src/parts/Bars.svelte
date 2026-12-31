<script lang="ts">
  import Provider from "../parts/Provider.svelte";
  import { ceiling } from "../lib/chart.ts";
  import { OTHER, tokens, type Slice } from "../lib/usage.ts";

  interface Props {
    slices: Slice[];
    names: string[];
    look: (name: string) => string;
    of: "tokens" | "usd";
    show: (value: number) => string;
    what: string;
    machines?: boolean;
  }
  let { slices, names, look, of, show, what, machines = false }: Props = $props();

  const LABELS = 7;

  let at = $state<number | null>(null);

  const all = $derived([...names, OTHER]);
  const value = (slice: Slice, name: string) => slice.parts.find((part) => part.name === name)?.[of] ?? 0;
  const whole = (slice: Slice) => slice.parts.reduce((sum, part) => sum + part[of], 0);
  const top = $derived(ceiling(Math.max(0, ...slices.map(whole))));
  const mark = (value: number) => (of === "usd" ? `$${tokens(value)}` : tokens(value));
  const width = $derived(100 / Math.max(1, slices.length));
  const step = $derived(Math.ceil(slices.length / LABELS));
  const bars = $derived(
    slices.map((slice) => {
      let base = 0;
      return all.flatMap((name) => {
        const height = (value(slice, name) / top) * 100;
        base += height;
        return height > 0 ? [{ name, height, y: 100 - base }] : [];
      });
    }),
  );
  const chosen = $derived(at === null ? null : (slices[at] ?? null));
  const legend = $derived(
    all
      .map((name) => ({
        name,
        used: chosen ? value(chosen, name) : slices.reduce((sum, slice) => sum + value(slice, name), 0),
        isShown: slices.some((slice) => value(slice, name) > 0),
      }))
      .filter(({ isShown }) => isShown),
  );

  function day(key: string, isLong: boolean): string {
    const isMonth = key.length === 7;
    const date = new Date(`${isMonth ? `${key}-01` : key}T00:00:00Z`);
    const style: Intl.DateTimeFormatOptions = isMonth
      ? { month: "short", ...(isLong && { year: "numeric" }) }
      : slices.length <= LABELS && !isLong
        ? { weekday: "short" }
        : { day: "numeric", month: "short", ...(isLong && { weekday: "short" }) };
    return date.toLocaleDateString("en-GB", { ...style, timeZone: "UTC" });
  }

  function point(event: PointerEvent & { currentTarget: SVGSVGElement }) {
    const area = event.currentTarget.getBoundingClientRect();
    const share = (event.clientX - area.left) / area.width;
    at = Math.min(slices.length - 1, Math.max(0, Math.floor(share * slices.length)));
  }
</script>

<ul class="legend">
  <li>
    <span class="when">{chosen ? `${day(chosen.key, true)}${chosen.isPartial ? ", so far" : ""}` : "Together"}</span>
    <b>{show(chosen ? whole(chosen) : slices.reduce((sum, slice) => sum + whole(slice), 0))}</b>
  </li>
  {#each legend as { name, used } (name)}<li><i class={look(name)}></i>{#if !machines}<Provider {name} />{/if}{name} <b>{show(used)}</b></li>{/each}
</ul>
<div class="chart bars">
  <svg
    role="img"
    aria-label="{what}: {slices.map((slice) => `${day(slice.key, true)} ${show(whole(slice))}`).join(', ')}"
    onpointermove={point}
    onpointerleave={() => (at = null)}
  >
    {#each [0, 50, 100] as part}<line class="grid" x1="0" x2="100%" y1="{part}%" y2="{part}%" />{/each}
    {#each bars as parts, index (slices[index]?.key)}
      <g class={{ dim: at !== null && at !== index, partial: slices[index]?.isPartial }}>
        {#each parts as { name, height, y } (name)}
          <rect class={look(name)} style:y={y + "%"} style:height={height + "%"} x="{(index + 0.14) * width}%" width="{width * 0.72}%" />
        {/each}
      </g>
    {/each}
  </svg>
  <span>{mark(top)}</span><span>{mark(top / 2)}</span><span>0</span>
</div>
<svg class="days" aria-hidden="true">
  {#each slices as slice, index (slice.key)}
    {#if (slices.length - 1 - index) % step === 0}
      <text x="{(index + 0.5) * width}%" y="1em">{day(slice.key, false)}</text>
    {/if}
  {/each}
</svg>
