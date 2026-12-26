<script lang="ts">
  import { cellSize, hexagon, parts, places, share, short, size } from "../lib/comb.ts";
  import type { Report } from "../lib/types.ts";

  let { name, report, isBrief = false }: { name: string; report: Report; isBrief?: boolean } = $props();

  let picked = $state<string | null>(null);

  const cell = $derived(cellSize(report.ram_total));
  const cells = $derived(Math.max(1, Math.round(report.ram_total / cell)));
  const field = $derived(places(cells));
  const groups = $derived.by(() => {
    const shown = parts(report);
    const counts = share(shown, cells);
    const seen = new Map<string, number>();
    let next = 0;
    let shade = 0;
    return shown.map((part, index) => {
      const label = `${part.kind} ${part.name} ${part.where ?? ""}`;
      const again = seen.get(label) ?? 0;
      seen.set(label, again + 1);
      const look = part.kind === "held" ? `held held-${Math.min(4, (shade += 1))}` : part.kind;
      return { ...part, look, key: `${label} ${again}`, spots: field.spots.slice(next, (next += counts[index]!)) };
    });
  });
  const pointed = $derived(groups.find((group) => group.key === picked));
</script>

<figure class={["comb", { picking: picked !== null }]}>
  <svg
    viewBox="0 0 {field.width.toFixed(1)} {field.height}"
    role="img"
    aria-label="RAM of {name}, {size(report.ram_free)} free of {size(report.ram_total)}"
  >
    {#each groups as group (group.key)}
      <g
        class={[group.look, { picked: picked === group.key }]}
        role="presentation"
        onpointerenter={() => (picked = group.key)}
        onpointerleave={() => (picked = null)}
      >
        {#each group.spots as spot}
          <path d="M{hexagon(spot)}Z" fill="transparent" stroke="transparent" stroke-width="0.05" />
          <polygon points={hexagon(spot, 8.4)} pointer-events="none" />
        {/each}
      </g>
    {/each}
  </svg>
  {#if isBrief}
    <figcaption class="pointed">
      {#if pointed}
        <i class={pointed.look}></i>
        <span>{pointed.name}{pointed.where ? ` in ${short(pointed.where)}` : ""}</span>
        <b>{size(pointed.bytes)}</b>
      {:else}
        One hexagon is {size(cell)} of RAM
      {/if}
    </figcaption>
  {:else}
    <figcaption>
      <p>{size(report.ram_total)} of RAM, one hexagon is {size(cell)}</p>
      <ul>
        {#each groups as group (group.key)}
          <li
            class={{ picked: picked === group.key }}
            onpointerenter={() => (picked = group.key)}
            onpointerleave={() => (picked = null)}
          >
            <i class={group.look}></i>
            <span title={group.where && short(group.where)}>{group.name}</span>
            <b>{size(group.bytes)}</b>
          </li>
        {/each}
      </ul>
    </figcaption>
  {/if}
</figure>
