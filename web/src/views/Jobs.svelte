<script lang="ts">
  import { size } from "../lib/comb.ts";
  import { count, ended, heard, jobs, readable, stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Choice from "../parts/Choice.svelte";
  import Head from "../parts/Head.svelte";
  import JobsPart from "../parts/Jobs.svelte";
  import Name from "../parts/Name.svelte";
  import Silent from "../parts/Silent.svelte";
  import Stat from "../parts/Stat.svelte";
  import StateDot from "../parts/StateDot.svelte";

  let { machines }: { machines: Machine[] } = $props();

  let wanted = $state("");

  const only = $derived(machines.some(({ name }) => name === wanted) ? wanted : "");
  const chosen = $derived(machines.filter(({ name }) => !only || name === only));
  const picked = $derived(heard(chosen, hub.now));
  const queue = $derived(jobs(picked));
  const running = $derived(queue.filter((job) => job.state !== "waiting"));
  const over = $derived(ended(picked));
  const killed = $derived(over.filter((run) => run.killed).length);
  const promised = $derived(running.reduce((sum, job) => sum + job.ram, 0));
  const used = $derived(running.reduce((sum, job) => sum + job.ram_used, 0));
  const split = (bytes: number) => size(bytes).split(" ") as [string, string];
  const [ram, unit] = $derived(split(promised));
  const room = $derived(readable(picked).map(({ name, report }) => ({ name, report, free: Math.max(0, report.ram_free - report.ram_kept) })));
</script>

<Head title="Jobs">
  {#if machines.length > 1}
    <Choice
      label="Machine"
      options={[["", "All machines"], ...machines.map(({ name }) => [name, name] as const)]}
      bind:value={() => only, (only) => (wanted = only)}
    />
  {/if}
</Head>

<div class="strip">
  <Stat label="Running" value={String(running.length)} note="on {count(new Set(running.map((job) => job.machine)).size, 'machine')}" />
  <Stat label="Waiting" value={String(queue.length - running.length)} note="for room" />
  <Stat label="RAM held for jobs" value={promised ? ram : "0"} of={promised ? unit : "GiB"} note="{size(used)} used" />
  <Stat label="Ended in the last day" value={String(over.length)} note={killed ? `${killed} killed` : "none killed"} />
</div>

<Silent machines={chosen} />

<JobsPart machines={picked} />

<section class="block">
  <div class="over"><h2>Room for jobs</h2></div>
  <table class="cards">
    <thead><tr><th>Machine</th><th>State</th><th class="number">RAM</th><th class="number">Threads</th></tr></thead>
    <tbody>
      {#each room as { name, report, free } (name)}
        {const machine = $derived(picked.find((machine) => machine.name === name))}
        <tr>
          <td><Name {name} /></td>
          <td>{#if machine}<StateDot state={stateOf(machine, hub.now)} />{/if}</td>
          <td class="number" data-label="RAM"><b>{size(free)}</b> <span>of {size(report.ram_total)}</span></td>
          <td class="number" data-label="Threads">{report.threads}</td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>
