<script lang="ts">
  import { KEY, short, size } from "../lib/comb.ts";
  import { freeForJobs, graphics, heard, jobs, percent, readable, stateOf, systemDisk } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { machinePath } from "../lib/route.ts";
  import type { State } from "../lib/types.ts";
  import AddMachine from "../parts/AddMachine.svelte";
  import Ago from "../parts/Ago.svelte";
  import Badge from "../parts/Badge.svelte";
  import Comb from "../parts/Comb.svelte";
  import Head from "../parts/Head.svelte";
  import Limits from "../parts/Limits.svelte";
  import { layout, save, type Layout } from "../lib/look.ts";
  import { router } from "../lib/router.svelte.ts";
  import Choice from "../parts/Choice.svelte";
  import MachineDetails from "../parts/MachineDetails.svelte";
  import Load from "../parts/Load.svelte";
  import Queue from "../parts/Queue.svelte";
  import Reserved from "../parts/Reserved.svelte";
  import StateDot from "../parts/StateDot.svelte";
  import Unread from "../parts/Unread.svelte";

  let { state: snapshot }: { state: State } = $props();

  let mode = $state<Layout>(layout());
  let expanded = $state<string | null>(null);
  const rank = (name: string) => Number(!!hub.looks.get(name)?.favourite);
  const machines = $derived(snapshot.machines.toSorted((a, b) => rank(b.name) - rank(a.name)));
  const comparison = $derived(router.path === "/machines");
  function choose(value: Layout) {
    mode = value;
    save("skep.layout", value);
  }
  const counted = $derived(readable(heard(machines, hub.now)));
  const running = $derived(jobs(counted).filter((job) => job.state !== "waiting").length);
  const waiting = $derived(jobs(counted).length - running);
  const free = $derived(counted.reduce((sum, { report }) => sum + freeForJobs(report, hub.now), 0));
  const most = $derived(Math.max(0, ...readable(machines).map(({ report }) => report.ram_total)));
  const rows = $derived(most / hub.cell > 72 ? 4 : 3);
  const columns = $derived(Math.ceil(most / hub.cell / rows));
</script>

{#snippet identity(machine: State["machines"][number])}
  <a class="who" href={machinePath(machine.name)}>
    <Badge name={machine.name} size="large" /><span>{machine.name}{rank(machine.name) ? " ★" : ""}</span>
  </a>
{/snippet}

{#snippet toggle(name: string)}
  <button class="reveal" aria-label="Details for {name}" aria-expanded={expanded === name}
    onclick={() => (expanded = expanded === name ? null : name)}>
    {expanded === name ? "Hide" : "Details"}
  </button>
{/snippet}

<Head title={machines.length ? (comparison ? "Machines" : "Overview") : "No machine is linked yet"}>
    <AddMachine />
    {#snippet says()}
      {#if counted.length}<b>{size(free)}</b> of RAM free for jobs{#if running + waiting}, <b>{running}</b> running, <b>{waiting}</b> waiting{/if}.{/if}
      {#if counted.length < machines.length}<strong class="error">{counted.length} of {machines.length} machines could be read.</strong>{/if}
    {/snippet}
</Head>

{#if machines.length === 0}
  <p class="none">Add a machine to get a setup command for Linux or macOS.</p>
{:else}
  <div class={["home", { comparison }]}>
    <section class="fleet">
      <div class="over view-mode">
        <h2>{comparison ? "Compare" : "Machines"}</h2>
        <Choice label="Machine layout" options={[["grid", "Grid"], ["list", "List"]] as const} bind:value={() => mode, choose} />
      </div>
      {#if mode === "grid"}
        <div class="machine-grid">
          {#each machines as machine (machine.name)}
            {const report = $derived(machine.report)}
            {const own = $derived(stateOf(machine, hub.now))}
            <article class={{ old: own === "silent" }}>
              <div class="over">{@render identity(machine)}{@render toggle(machine.name)}</div>
              <div class="status"><StateDot state={own} />{#if report}<Ago at={machine.seen} />{/if}</div>
              {#if report && !report.error}
                <p class="room"><b>{size(freeForJobs(report, hub.now))}</b> {own === "silent" ? "free at last report" : "free for jobs"}</p>
                <Comb name={machine.name} {report} {rows} {columns} />
                <div class="counts">
                  <span>{report.jobs.filter((job) => job.state === "running").length} running</span>
                  <span>{report.jobs.filter((job) => job.state === "waiting").length} waiting</span>
                  <span>CPU {percent(report.processor)}</span>
                </div>
                {#if expanded !== machine.name}<Reserved {machine} />{/if}
              {:else}
                <p class={{ error: !!report }}>{report?.error ?? "It has not reported yet."}</p>
              {/if}
              {#if expanded === machine.name}<MachineDetails {machine} old={own === "silent"} />{/if}
            </article>
          {/each}
        </div>
      {:else}
      <div class="compare-scroll">
      <table class="machines">
        <thead>
          <tr>
            <th>Machine</th><th>RAM</th><th class="number">Free for jobs</th><th class="number">Processor</th>
            <th class="number">GPU memory</th><th class="number">System disk</th>
          </tr>
        </thead>
        <tbody>
          {#each machines as machine (machine.name)}
            {const report = $derived(machine.report)}
            {const own = $derived(stateOf(machine, hub.now))}
            <tr class={{ old: own === "silent" }}>
              <td class="main">
                {@render identity(machine)}
                <StateDot state={own} />
                {#if report}<small><Ago at={machine.seen} /></small>{/if}
                {@render toggle(machine.name)}
              </td>
              {#if report && !report.error}
                {const card = $derived(graphics(report))}
                {const disk = $derived(systemDisk(report.disks))}
                {const isLow = $derived(!!disk && disk.free < (disk.kept ?? report.disk_kept))}
                <td class="wide"><Comb name={machine.name} {report} {rows} {columns} />{#if expanded !== machine.name}<Reserved {machine} />{/if}</td>
                <td class="number" data-label="Free for jobs">
                  <b>{size(freeForJobs(report, hub.now))}</b><small>of {size(report.ram_total)}</small>
                </td>
                <td class="number" data-label="Processor">
                  <b>{percent(report.processor)}</b>
                  <small>of {report.threads} threads</small>
                </td>
                <td class="number" data-label="GPU memory">
                  {#if card}<b>{size(card.free)}</b><small>free of {size(card.total)}</small>{:else}<small>No GPU</small>{/if}
                </td>
                <td class={["number", { low: isLow }]} data-label="System disk">
                  {#if disk}
                    <b>{size(disk.free)}</b><small>{isLow ? `under ${size(disk.kept ?? report.disk_kept)}` : "free"}</small>
                  {:else}
                    <small>None read</small>
                  {/if}
                </td>
              {:else}
                <td class="wide" colspan="5">
                  {#if report}<span class="error">{report.error}</span>{:else}<span class="none">It has not reported yet.</span>{/if}
                </td>
              {/if}
            </tr>
            {#if expanded === machine.name}
              <tr class="expanded"><td class="wide" colspan="6"><MachineDetails {machine} old={own === "silent"} /></td></tr>
            {/if}
          {/each}
        </tbody>
      </table>
      </div>
      {/if}
      {#if readable(machines).length}
        <ul class="key" aria-label="What the hexagons show">
          <li>One hexagon is {size(hub.cell)}</li>
          {#each KEY as { looks, name } (name)}
            <li>{#each looks as look}<i class={look}></i>{/each}{name}</li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="attention">
      <div class="over"><h2>Needs a look</h2></div>
      {#if snapshot.attention.length}
        <ul class="alerts">
          {#each snapshot.attention as alert}
            <li class={{ urgent: alert.is_urgent }}>
              {#if alert.machine}<a href={machinePath(alert.machine)}>{alert.title}</a>{:else}<strong>{alert.title}</strong>{/if}
              <Ago at={alert.since} />
              <span>{short(alert.detail)}</span>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="none">Nothing needs you.</p>
      {/if}
    </section>

    <section class="now">
      <div class="over"><h2><a href="/jobs">Jobs</a></h2></div>
      {#if counted.length}<Queue machines={counted} isFleet={machines.length > 1} />{:else}<Unread isLinked />{/if}
    </section>

    <div class="quotas"><Limits machines={snapshot.machines} /></div>

    <div class="load"><Load machines={snapshot.machines} /></div>
  </div>
{/if}
