<script lang="ts">
  import { size } from "../lib/comb.ts";
  import { byKind, count, disks, heard, percent, places, readable, space } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Choice from "../parts/Choice.svelte";
  import Folders from "../parts/Folders.svelte";
  import Head from "../parts/Head.svelte";
  import Meter from "../parts/Meter.svelte";
  import Name from "../parts/Name.svelte";
  import Silent from "../parts/Silent.svelte";
  import Stat from "../parts/Stat.svelte";

  let { machines }: { machines: Machine[] } = $props();

  let kind = $state<"all" | "low">("all");

  const counted = $derived(heard(machines, hub.now));
  const all = $derived(disks(counted));
  const low = $derived(all.filter(({ isLow }) => isLow));
  const picked = $derived(kind === "low" ? low : all);
  const whole = $derived(space(all));
  const used = $derived(whole.total - whole.free);
  const tint = (name: string) => `tint-${hub.looks.get(name)?.tint ?? 1}`;
  const segments = $derived.by(() => {
    let from = 0;
    return machines.flatMap(({ name }) => {
      const own = space(all.filter(({ machine }) => machine === name));
      const bytes = own.total - own.free;
      if (!bytes || !whole.total) return [];
      const segment = { name, bytes, x: from, width: bytes / whole.total };
      from += segment.width;
      return [segment];
    });
  });
  const failed = $derived(
    readable(counted).flatMap(({ name, report }) =>
      report.disks.flatMap((disk) => (disk.error ? [`${name} ${disk.folder}: ${disk.error}`] : [])),
    ),
  );
  const cleanable = $derived(byKind(places(counted)));
  const freed = $derived(cleanable.reduce((sum, [, bytes]) => sum + bytes, 0));
  const split = (bytes: number) => size(bytes).split(" ") as [string, string];
  const [usedValue, usedUnit] = $derived(split(used));
  const [freeValue, freeUnit] = $derived(split(whole.free));
  const [freedValue, freedUnit] = $derived(split(freed));
</script>

<Head title="Storage" />

<Silent {machines} />

<div class="strip">
  <Stat label="Used" value={usedValue} of={usedUnit} note="of {size(whole.total)}" />
  <Stat label="Free" value={freeValue} of={freeUnit} note="on {count(all.length, 'disk')}" />
  <Stat label="Worth cleaning" value={freed ? freedValue : "0"} of={freed ? freedUnit : "GiB"} note={cleanable[0] ? `most of it ${cleanable[0][0].toLowerCase()}` : "nothing large"} />
  <Stat label="Low on space" value={String(low.length)} note={low.map(({ machine, folder }) => `${machine} ${folder}`).join(", ") || "no disk"} isBad={low.length > 0} />
</div>

<div class="block">
  <svg class="stack" role="img" aria-label={segments.map(({ name, bytes }) => `${name} uses ${size(bytes)}`).join(", ")}>
    {#each segments as { name, bytes, x, width } (name)}
      <rect class={tint(name)} x="{x * 100}%" width="{width * 100}%" height="100%"><title>{name}: {size(bytes)}</title></rect>
    {/each}
  </svg>
  <ul class="legend more">
    {#each segments as { name, bytes } (name)}<li><i class={tint(name)}></i>{name} <b>{size(bytes)}</b></li>{/each}
  </ul>
</div>

<section class="block">
  <div class="over">
    <h2>Disks</h2>
    <Choice label="Disks shown" options={[["all", "All", all.length], ["low", "Low on space", low.length]]} bind:value={kind} />
  </div>
  {#each failed as text}<p class="error">{text}</p>{/each}
  {#if picked.length}
    <table class="cards ranked">
      <thead><tr><th>Machine</th><th>Disk</th><th>Used, with a mark where the space to keep starts</th><th class="number">Used</th><th class="number">Free</th></tr></thead>
      <tbody>
        {#each picked as disk (`${disk.machine} ${disk.folder}`)}
          <tr>
            <td class="tight"><Name name={disk.machine} /></td>
            <td class="tight">{disk.folder}</td>
            <td class="wide">
              <Meter
                name="{disk.machine} {disk.folder}"
                share={disk.share}
                peak={1 - disk.keeps / disk.total}
                isLow={disk.isLow}
                tint={tint(disk.machine)}
                isThick
              />
            </td>
            <td class="number" data-label="Used"><b>{percent(disk.share)}</b></td>
            <td class="number" data-label="Free">{size(disk.free)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p class="none">{kind === "low" ? "No disk is low on space." : "No disk was read."}</p>
  {/if}
</section>

<Folders machines={counted} />
