<script lang="ts">
  import { KEY, short, size } from "../lib/comb.ts";
  import { freeForJobs, graphics, heard, jobs, percent, readable, stateOf, systemDisk } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { machinePath } from "../lib/route.ts";
  import type { State } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Badge from "../parts/Badge.svelte";
  import Comb from "../parts/Comb.svelte";
  import Head from "../parts/Head.svelte";
  import Limits from "../parts/Limits.svelte";
  import Load from "../parts/Load.svelte";
  import Queue from "../parts/Queue.svelte";
  import Reserved from "../parts/Reserved.svelte";
  import StateDot from "../parts/StateDot.svelte";
  import Unread from "../parts/Unread.svelte";

  let { state }: { state: State } = $props();

  const machines = $derived(state.machines);
  const counted = $derived(readable(heard(machines, hub.now)));
  const running = $derived(jobs(counted).filter((job) => job.state !== "waiting").length);
  const waiting = $derived(jobs(counted).length - running);
  const free = $derived(counted.reduce((sum, { report }) => sum + freeForJobs(report, hub.now), 0));
  const most = $derived(Math.max(0, ...readable(machines).map(({ report }) => report.ram_total)));
  const rows = $derived(most / hub.cell > 72 ? 4 : 3);
  const columns = $derived(Math.ceil(most / hub.cell / rows));
</script>

{#if machines.length === 0}
  <Head title="No machine is linked yet" />
  <ol class="steps">
    <li>Here, run <code>skep hub add &lt;name></code> to get a token.</li>
    <li>On that machine, run <code>skep join {location.origin}</code> and give it the token.</li>
    <li>Then keep <code>skep agent</code> running there.</li>
  </ol>
{:else}
  <Head title="Machines">
    {#snippet says()}
      {#if counted.length}<b>{size(free)}</b> of RAM free for jobs{#if running + waiting}, <b>{running}</b> running, <b>{waiting}</b> waiting{/if}.{/if}
      {#if counted.length < machines.length}<strong class="error">{counted.length} of {machines.length} machines could be read.</strong>{/if}
    {/snippet}
  </Head>

  <div class="home">
    <section class="fleet">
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
                <a class="who" href={machinePath(machine.name)}><Badge name={machine.name} />{machine.name}</a>
                <StateDot state={own} />
                {#if own === "silent"}<small><Ago at={machine.seen} /></small>{/if}
              </td>
              {#if report && !report.error}
                {const card = $derived(graphics(report))}
                {const disk = $derived(systemDisk(report.disks))}
                {const isLow = $derived(!!disk && disk.free < (disk.kept ?? report.disk_kept))}
                <td class="wide"><Comb name={machine.name} {report} {rows} {columns} /><Reserved {machine} /></td>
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
          {/each}
        </tbody>
      </table>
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
      {#if state.attention.length}
        <ul class="alerts">
          {#each state.attention as alert}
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

    <div class="quotas"><Limits {machines} /></div>

    <div class="load"><Load {machines} /></div>
  </div>
{/if}
