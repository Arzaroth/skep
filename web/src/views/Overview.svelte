<script lang="ts">
  import { KEY, short, size } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { State } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Comb from "../parts/Comb.svelte";
  import Title from "../parts/Title.svelte";

  const LATE = 60;

  let { state }: { state: State } = $props();

  const count = $derived(state.attention.length);
  const title = $derived(
    ["Nothing needs you", "One thing needs a look"][count] ?? `${count} things need a look`,
  );
  const jobs = (report: NonNullable<State["machines"][number]["report"]>, isWaiting: boolean) =>
    report.jobs.filter((job) => (job.state === "waiting") === isWaiting).length;
</script>

<section class="attention">
  {#if state.machines.length === 0}
    <h1>No machine is linked yet</h1>
    <ol class="steps">
      <li>Here, run <code>skep hub add &lt;name></code> to get a token.</li>
      <li>On that machine, run <code>skep join {location.origin}</code> and give it the token.</li>
      <li>Then keep <code>skep agent</code> running there.</li>
    </ol>
  {:else}
    <h1>{title}</h1>
    {#if count}
      <ul>
        {#each state.attention as alert}
          <li class={{ urgent: alert.is_urgent }}>
            <strong>{alert.title}</strong>
            <span>{short(alert.detail)}</span>
            <Ago at={alert.since} />
          </li>
        {/each}
      </ul>
    {/if}
  {/if}
</section>

<div class="overview">
  {#each state.machines as machine (machine.name)}
    {const report = $derived(machine.report)}
    <section class={["brief", { old: report !== null && hub.now - machine.seen > LATE }]}>
      <Title {machine} isLink />
      {#if !report}
        <p class="none">It has not reported yet.</p>
      {:else if report.error}
        <p class="error">{report.error}</p>
      {:else}
        <Comb name={machine.name} {report} isBrief />
        <p>
          {size(report.ram_free)} free of {size(report.ram_total)}, {Math.round(report.processor * 100)}% of the processor
        </p>
        <p class="none">{jobs(report, false)} running, {jobs(report, true)} waiting</p>
      {/if}
    </section>
  {/each}
</div>

{#if state.machines.some(({ report }) => report && !report.error)}
  <ul class="key" aria-label="What the hexagons show">
    {#each KEY as { looks, name } (name)}
      <li>{#each looks as look}<i class={look}></i>{/each}<span>{name}</span></li>
    {/each}
  </ul>
{/if}
