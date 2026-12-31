<script lang="ts">
  import { size } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { GLYPHS, TINTS } from "../lib/look.ts";
  import { machinePath } from "../lib/route.ts";
  import type { Machine } from "../lib/types.ts";
  import Vitals from "./Vitals.svelte";
  import Ago from "./Ago.svelte";
  import Queue from "./Queue.svelte";
  import Reserved from "./Reserved.svelte";

  let { machine, old }: { machine: Machine; old: boolean } = $props();
  const name = $derived(machine.name);
  const look = $derived(hub.looks.get(name));
  const report = $derived(machine.report);
  const recent = $derived(report?.ended.toSorted((a, b) => b.at - a.at).slice(0, 3) ?? []);
  const colours = ["Teal", "Orange", "Blue", "Green", "Pink", "Amber", "Violet", "Red"];
</script>

<section class="peek" aria-label="Details for {name}">
  <div class="over">
    <a href={machinePath(name)}>Open {name}</a>
    {#if look}
      <button aria-label="Favourite {name}" aria-pressed={!!look.favourite} onclick={() => hub.identify(name, { favourite: !look?.favourite })}>
        {look.favourite ? "★ Favourite" : "☆ Favourite"}
      </button>
    {/if}
  </div>
  {#if look}
    <div class="identity">
      <label>Role
        <input maxlength="48" value={look.role ?? ""} placeholder="Build machine"
          onchange={(event) => hub.identify(name, { role: event.currentTarget.value.trim() })} />
      </label>
      <label>Group
        <input maxlength="32" value={look.group ?? ""} placeholder="Ungrouped" list="machine-groups"
          onchange={(event) => hub.identify(name, { group: event.currentTarget.value.trim() })} />
        <datalist id="machine-groups">
          {#each [...new Set([...hub.looks.values()].map(item => item.group).filter(Boolean))] as group}
            <option value={group}></option>
          {/each}
        </datalist>
      </label>
      <label>Symbol
        <select value={look.glyph} onchange={(event) => hub.identify(name, { glyph: event.currentTarget.value })}>
          {#each Object.keys(GLYPHS) as id}<option value={id}>{id}</option>{/each}
        </select>
      </label>
      <label>Colour
        <select value={look.tint} onchange={(event) => hub.identify(name, { tint: Number(event.currentTarget.value) })}>
          {#each colours.slice(0, TINTS) as colour, index}<option value={index + 1}>{colour}</option>{/each}
        </select>
      </label>
    </div>
  {/if}
  {#if report && !report.error}
    {#if old}<p class="error">Last report <Ago at={machine.seen} /></p>{/if}
    <Reserved {machine} />
    <Vitals {report} />
    {#if report.power || report.require_ac}
      <p class="none">{!report.power || report.power.source === "Unknown" ? "Power source unavailable" : report.power.source + " power"}{report.power?.battery == null ? "" : " · " + report.power.battery + "% battery"}{report.require_ac ? " · remote jobs require AC" : ""}</p>
    {/if}
    {#if report.held.length}
      <h3>Other memory use</h3>
      {#each report.held as holder}
        <p class="split"><span>{holder.name}</span><b>{size(holder.ram)}</b></p>
      {/each}
    {/if}
    <h3>Jobs</h3>
    <Queue machines={[machine]} isFleet={false} hasComb isOld={old} />
    {#if recent.length}
      <h3>Recent activity</h3>
      {#each recent as run}
        <p class="split"><span>{run.program} {run.killed ? "killed" : "ended"}</span><Ago at={run.at} /></p>
      {/each}
    {/if}
  {/if}
</section>

<style>
  .peek { padding-block: 0.9rem; min-width: 0; overflow-wrap: anywhere; }
  .identity, .identity label, .split { display: flex; align-items: center; gap: .6rem; }
  .identity { flex-wrap: wrap; gap: .5rem 1.2rem; margin-block: .8rem; }
  .identity input { min-width: 0; width: 12rem; }
  .identity label { min-width: 0; }
  .identity label, .split { color: var(--soft); font-size: .93rem; }
  .split { justify-content: space-between; margin-block: .3rem; }
  .split b, .split :global(time) { flex-shrink: 0; color: var(--ink); }
  h3 { margin-block: 1.25rem .4rem; font-size: 1rem; }
  button[aria-pressed=true] { color: var(--honey-ink); }
  .peek :global(.queue) { display: block; overflow-x: auto; }
</style>
