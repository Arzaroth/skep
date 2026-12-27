<script lang="ts">
  import { actions, enabled } from "../lib/actions.svelte.ts";
  import { size } from "../lib/comb.ts";
  import { freeForJobs, stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Comb from "../parts/Comb.svelte";
  import Ended from "../parts/Ended.svelte";
  import Facts from "../parts/Facts.svelte";
  import Folders from "../parts/Folders.svelte";
  import Head from "../parts/Head.svelte";
  import Past from "../parts/Past.svelte";
  import Queue from "../parts/Queue.svelte";
  import Reserved from "../parts/Reserved.svelte";
  import StateDot from "../parts/StateDot.svelte";

  let { machine }: { machine: Machine } = $props();

  const report = $derived(machine.report);
  const state = $derived(stateOf(machine, hub.now));
  const reserved = $derived(report?.reserved && report.reserved.until > hub.now ? report.reserved : null);
  const own = $derived([machine]);
</script>

<div class={["machine", { old: state === "silent" }]}>
  <Head title={machine.name} badge={machine.name}>
    {#if enabled(machine.name)}
      <button onclick={() => (actions.selected = { kind: "reserve", machine: machine.name, reserved })}>{reserved ? "Change reservation" : "Reserve"}</button>
      {#if reserved}
        <button onclick={() => (actions.selected = { kind: "release", machine: machine.name, reserved })}>Release</button>
      {/if}
    {:else if report?.controls === false}
      <small class="none">To enable controls, set <code>allow_actions = true</code> under [hub] on {machine.name}.</small>
    {/if}
    {#snippet says()}
      <StateDot {state} />
      {#if report && !report.error}<span><b>{size(freeForJobs(report, hub.now))}</b> of RAM free for jobs</span>{/if}
      <Reserved {machine} />
      {#if report}<span class="none">read <Ago at={machine.seen} /></span>{/if}
    {/snippet}
  </Head>
  {#if !report}
    <p>It has not reported yet.</p>
  {:else if report.error}
    <p class="error">{report.error}</p>
  {:else}
    <div class="now">
      <Comb name={machine.name} {report} rows={4} columns={16} hasList />
      <Facts {report} peak={machine.peak} />
    </div>
    <section class="block current">
      <div class="over"><h2>Jobs</h2></div>
      <Queue machines={own} isFleet={false} hasComb isOld={state === "silent"} />
    </section>
    <Past name={machine.name} />
  {/if}
  <Ended machines={own} only={machine.name} isLast={false} />
  {#if report && !report.error}<Folders machines={own} />{/if}
</div>
