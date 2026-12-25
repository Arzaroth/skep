<script lang="ts">
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Comb from "../parts/Comb.svelte";
  import Facts from "../parts/Facts.svelte";
  import Jobs from "../parts/Jobs.svelte";
  import Past from "../parts/Past.svelte";
  import StoragePart from "../parts/Storage.svelte";
  import Title from "../parts/Title.svelte";

  const LATE = 60;

  let { machine }: { machine: Machine } = $props();

  const report = $derived(machine.report);
</script>

<section class={["machine", { old: report !== null && hub.now - machine.seen > LATE }]}>
  <Title {machine} />
  {#if !report}
    <p>It has not reported yet.</p>
  {:else if report.error}
    <p class="error">{report.error}</p>
  {:else}
    <div class="now">
      <Comb name={machine.name} {report} />
      <Facts {report} peak={machine.peak} />
    </div>
    <Jobs {report} />
    {#if report.storage}<StoragePart found={report.storage} />{/if}
    <Past name={machine.name} />
  {/if}
</section>
