<script lang="ts">
  import { size } from "../lib/comb.ts";
  import { byKind, count, disks, heard, ordered, percent, places, readable, space, stateOf, type DiskOrder, type DiskRow } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Choice from "../parts/Choice.svelte";
  import Folders from "../parts/Folders.svelte";
  import Head from "../parts/Head.svelte";
  import Meter from "../parts/Meter.svelte";
  import Name from "../parts/Name.svelte";
  import Silent from "../parts/Silent.svelte";
  import Unread from "../parts/Unread.svelte";

  let { machines }: { machines: Machine[] } = $props();

  let wanted = $state<"all" | "low">("all");
  let order = $state<DiskOrder>("full");
  let pointed = $state("");
  let focused = $state("");
  let pinned = $state("");
  function focusDisk(disk: DiskRow) {
    pointed = "";
    focused = key(disk);
  }

  function pin(disk: DiskRow) {
    pointed = "";
    pinned = pinned === key(disk) ? "" : key(disk);
  }

  const key = (disk: DiskRow) => `${disk.machine} ${disk.folder}`;
  const tint = (disk: DiskRow) => `tint-${hub.looks.get(disk.machine)?.tint ?? 1}`;
  const offline = $derived(disks(machines.filter((machine) => stateOf(machine, hub.now) === "silent")));
  const counted = $derived(readable(heard(machines, hub.now)));
  const all = $derived(disks(counted));
  const low = $derived(all.filter(({ isLow }) => isLow));
  const kind = $derived(low.length ? wanted : "all");
  const picked = $derived(ordered(kind === "low" ? low : all, order));
  const active = $derived(picked.find((disk) => key(disk) === (pointed || focused || pinned)));
  const total = $derived(space(picked));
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
    <Silent {machines} />
  {/snippet}
</Head>

{#if counted.length}
  {#if all.length || cleanable.length}
    <dl class="readings">
      {#if all.length}
      <div><dt>Used</dt><dd>{size(whole.total - whole.free)}</dd><small>of {size(whole.total)}</small></div>
      <div><dt>Free</dt><dd>{size(whole.free)}</dd><small>Across {count(all.length, "disk")}</small></div>
      <div><dt>Low on space</dt><dd class={{ error: low.length }}>{low.length}</dd><small>Below reserve</small></div>
      {/if}
      {#if cleanable[0]}<div><dt>Worth cleaning</dt><dd>{size(freed)}</dd><small>Mostly {cleanable[0][0]}</small></div>{/if}
    </dl>
  {/if}
  <section>
    <div class="over">
      <h2>Disks</h2>
      <div class="picks">
        {#if low.length}
          <Choice label="Disks shown" options={[["all", "All", all.length], ["low", "Low on space", low.length]]} bind:value={() => kind, (kind) => (wanted = kind)} />
        {/if}
        <select aria-label="Sort disks" bind:value={order}>
          <option value="full">Most full</option>
          <option value="room">Least above reserve</option>
          <option value="name">Machine name</option>
        </select>
      </div>
    </div>
    {#each failed as text}<p class="error">{text}</p>{/each}
    {#if picked.length}
      <div class="capacity" aria-hidden="true">
        {#each picked as disk (key(disk))}
          <span class={[tint(disk), { dim: active && active !== disk }]} style:width={`${100 * (disk.total - disk.free) / total.total}%`}></span>
        {/each}
      </div>
      <p class="disk-detail" aria-live="polite">
        {#if active}
          <b>{active.machine} {active.folder}</b> · {size(active.total - active.free)} used of {size(active.total)} ·
          {size(active.keeps)} reserved · <b class={{ low: active.isLow }}>{size(Math.abs(active.free - active.keeps))} {active.isLow ? "below" : "above"} reserve</b>
        {:else}
          <b>{size(total.total - total.free)} used</b> of {size(total.total)} · {size(total.free)} free. Select a disk to see its reserve.
        {/if}
      </p>
      <table class="rows">
        <thead><tr><th>Machine</th><th>Disk</th><th colspan="2">Used</th><th class="number">Free</th><th class="number">Above reserve</th></tr></thead>
        <tbody>
          {#each picked as disk (key(disk))}
            <tr class={{ picked: active === disk }}
              onpointermove={() => (pointed = key(disk))} onpointerleave={() => (pointed = "")}
              onfocusin={() => focusDisk(disk)} onfocusout={() => (focused = "")}
            >
              <td><Name name={disk.machine} /></td>
              <td class="path">
                <button class="disk-path" aria-label="Reserve details for {disk.machine} {disk.folder}" aria-pressed={pinned === key(disk)}
                  onclick={() => pin(disk)}>{disk.folder}</button>
              </td>
              <td class="wide most">
                <Meter tint={tint(disk)} name="{disk.machine} {disk.folder}" share={disk.share} mark={1 - disk.keeps / disk.total} isLow={disk.isLow} />
              </td>
              <td class="number" data-label="Used">{percent(disk.share)}</td>
              <td class="number" data-label="Free">{size(disk.free)}</td>
              <td class={["number", { low: disk.isLow }]} data-label="Above reserve">
                <b>{disk.isLow ? "−" : ""}{size(Math.abs(disk.free - disk.keeps))}</b>
              </td>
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

{#if offline.length}
  <details class="block">
    <summary>Last readings from silent machines ({count(offline.length, "disk")})</summary>
    <p class="none about">These disks are left out of the totals.</p>
    <table class="rows">
      <thead><tr><th>Machine</th><th>Disk</th><th>Free at last report</th><th class="number">Read</th></tr></thead>
      <tbody>
        {#each offline as disk (key(disk))}
          <tr>
            <td><Name name={disk.machine} /></td>
            <td class="path">{disk.folder}</td>
            <td data-label="Free at last report">{size(disk.free)} of {size(disk.total)}</td>
            <td class="number"><Ago at={machines.find((m) => m.name === disk.machine)!.seen} /></td>
          </tr>
        {/each}
      </tbody>
    </table>
  </details>
{/if}

<style>
  .capacity {
    display: flex;
    height: 1.25rem;
    border-radius: .4rem;
    overflow: hidden;
    margin-top: 1.1rem;
    background: var(--free);
  }

  .capacity span {
    background: linear-gradient(color-mix(in srgb, white 14%, var(--tint)), var(--tint));
    box-shadow: inset -1px 0 var(--ground);
  }

  .capacity .dim {
    opacity: 0.4;
  }

  .disk-detail {
    margin: 0.6rem 0 1.1rem;
    overflow-wrap: anywhere;
    color: var(--soft);
  }

  @media (width < 48rem) {
    .disk-detail {
      min-height: 3lh;
    }

    .rows tr.picked {
      background: var(--raised);
    }
  }

  .disk-detail b:not(.low) {
    color: var(--ink);
  }

  .disk-path {
    min-width: 2rem;
    padding: 0.3rem 0.55rem;
    overflow-wrap: anywhere;
  }

  .disk-path[aria-pressed="true"] {
    background: var(--ink);
    color: var(--ground);
  }

  summary {
    cursor: pointer;
    font-weight: 600;
  }
</style>
