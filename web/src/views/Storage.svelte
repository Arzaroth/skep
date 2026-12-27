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
  import Unread from "../parts/Unread.svelte";

  let { machines }: { machines: Machine[] } = $props();

  let wanted = $state<"all" | "low">("all");

  const counted = $derived(readable(heard(machines, hub.now)));
  const all = $derived(disks(counted));
  const low = $derived(all.filter(({ isLow }) => isLow));
  const kind = $derived(low.length ? wanted : "all");
  const picked = $derived(kind === "low" ? low : all);
  const whole = $derived(space(all));
  const failed = $derived(
    counted.flatMap(({ name, report }) =>
      report.disks.flatMap((disk) => (disk.error ? [`${name} ${disk.folder}: ${disk.error}`] : [])),
    ),
  );
  const cleanable = $derived(byKind(places(counted)));
  const freed = $derived(cleanable.reduce((sum, [, bytes]) => sum + bytes, 0));
</script>

<Head title="Storage">
  {#snippet says()}
    {#if all.length}<b>{size(whole.free)}</b> free of {size(whole.total)} on {count(all.length, "disk")}{#if low.length}, <strong class="error">{low.length} low on space</strong>{/if}.{/if}
    {#if cleanable[0]}<b>{size(freed)}</b> worth cleaning, most of it {cleanable[0][0]}.{/if}
    <Silent {machines} />
  {/snippet}
</Head>

{#if counted.length}
  <section>
    <div class="over">
      <h2>Disks</h2>
      {#if low.length}
        <Choice label="Disks shown" options={[["all", "All", all.length], ["low", "Low on space", low.length]]} bind:value={() => kind, (kind) => (wanted = kind)} />
      {/if}
    </div>
    {#each failed as text}<p class="error">{text}</p>{/each}
    {#if picked.length}
      <table class="rows">
        <thead><tr><th>Machine</th><th>Disk</th><th colspan="2">Used</th><th class="number">Free</th></tr></thead>
        <tbody>
          {#each picked as disk (`${disk.machine} ${disk.folder}`)}
            <tr>
              <td><Name name={disk.machine} /></td>
              <td class="path">{disk.folder}</td>
              <td class="wide most">
                <Meter name="{disk.machine} {disk.folder}" share={disk.share} mark={1 - disk.keeps / disk.total} isLow={disk.isLow} />
              </td>
              <td class="number" data-label="Used">{percent(disk.share)}</td>
              <td class={["number", { low: disk.isLow }]} data-label="Free"><b>{size(disk.free)}</b> <small>of {size(disk.total)}</small></td>
            </tr>
          {/each}
        </tbody>
      </table>
      <p class="none about">The mark on a bar is where the space to keep starts.</p>
    {:else}
      <p class="none">No disk was read.</p>
    {/if}
  </section>

  <Folders machines={counted} />
{:else}
  <Unread isLinked={machines.length > 0} />
{/if}
