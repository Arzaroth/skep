<script lang="ts">
  import { fieldHeight, fieldWidth, hexagon, parts, places, share, short, size } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Report } from "../lib/types.ts";

  interface Props {
    name: string;
    report: Report;
    rows: number;
    columns: number;
    hasList?: boolean;
  }
  let { name, report, rows, columns, hasList = false }: Props = $props();

  const cells = $derived(Math.max(1, Math.round(report.ram_total / hub.cell)));
  const field = $derived(places(cells, rows));
  const width = $derived(fieldWidth(Math.max(columns, field.columns)));
  const groups = $derived.by(() => {
    const shown = parts(report, hub.now);
    const counts = share(shown, cells);
    const seen = new Map<string, number>();
    let next = 0;
    let shade = 0;
    return shown.map((part, index) => {
      const label = part.pid === undefined ? `${part.kind} ${part.name}` : String(part.pid);
      const again = seen.get(label) ?? 0;
      seen.set(label, again + 1);
      const look = part.kind === "held" ? `held held-${Math.min(4, (shade += 1))}` : part.kind;
      const key = `${name} ${label}${again ? ` ${again}` : ""}`;
      return { ...part, look, key, spots: field.spots.slice(next, (next += counts[index]!)) };
    });
  });
  const pointed = $derived(groups.some(({ key }) => key === hub.pointed) ? hub.pointed : null);
  const isDim = $derived(groups.some(({ key, spots }) => key === pointed && spots.length));
  const point = (key: string | null) => (hub.pointed = key);
</script>

<figure class={["comb", { picking: isDim }]}>
  <svg
    viewBox="0 0 {width.toFixed(1)} {fieldHeight(rows)}"
    role="img"
    aria-label="RAM of {name}, {size(report.ram_free)} free of {size(report.ram_total)}"
  >
    {#each groups as group (group.key)}
      <g
        class={[group.look, { picked: pointed === group.key }]}
        role="presentation"
        onpointerenter={() => point(group.key)}
        onpointerleave={() => point(null)}
      >
        <title>{group.name}{group.where ? ` in ${short(group.where)}` : ""}: {size(group.bytes)}</title>
        {#each group.spots as spot}
          <path d="M{hexagon(spot)}Z" fill="transparent" stroke="transparent" stroke-width="0.05" />
          <polygon points={hexagon(spot, 8.4)} pointer-events="none" />
        {/each}
      </g>
    {/each}
  </svg>
  {#if hasList}
    <figcaption>
      <ul>
        {#each groups as group (group.key)}
          <li
            class={{ picked: pointed === group.key }}
            onpointerenter={() => point(group.key)}
            onpointerleave={() => point(null)}
          >
            <i class={group.look}></i>
            <span title={group.where && short(group.where)}>{group.name}</span>
            <b>{size(group.bytes)}</b>
          </li>
        {/each}
      </ul>
      <p>One hexagon is {size(hub.cell)} of RAM.</p>
    </figcaption>
  {/if}
</figure>
