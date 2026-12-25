<script lang="ts">
  import { stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Comb from "../parts/Comb.svelte";
  import Facts from "../parts/Facts.svelte";
  import Folders from "../parts/Folders.svelte";
  import Head from "../parts/Head.svelte";
  import Jobs from "../parts/Jobs.svelte";
  import Past from "../parts/Past.svelte";
  import Reserved from "../parts/Reserved.svelte";
  import StateDot from "../parts/StateDot.svelte";

  let { machine }: { machine: Machine } = $props();

  const report = $derived(machine.report);
  const state = $derived(stateOf(machine, hub.now));
  const own = $derived([machine]);
</script>

<section class={["machine", { old: state === "silent" }]}>
  <Head title={machine.name} badge={machine.name}>
    <StateDot {state} />
    {#if report}<span class="none">read <Ago at={machine.seen} /></span>{/if}
    <Reserved {machine} />
  </Head>
  {#if !report}
    <p>It has not reported yet.</p>
  {:else if report.error}
    <p class="error">{report.error}</p>
  {:else}
    <div class="now">
      <Comb name={machine.name} {report} />
      <Facts {report} peak={machine.peak} />
    </div>
    <Past name={machine.name} />
    <Jobs machines={own} />
    <Folders machines={own} />
  {/if}
</section>
