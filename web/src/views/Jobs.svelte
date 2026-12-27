<script lang="ts">
  import { size } from "../lib/comb.ts";
  import { count, heard, jobs, readable } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Choice from "../parts/Choice.svelte";
  import Ended from "../parts/Ended.svelte";
  import Head from "../parts/Head.svelte";
  import Queue from "../parts/Queue.svelte";
  import Silent from "../parts/Silent.svelte";
  import Workers from "../parts/Workers.svelte";
  import Unread from "../parts/Unread.svelte";

  let { machines }: { machines: Machine[] } = $props();

  let wanted = $state("");

  const only = $derived(machines.some(({ name }) => name === wanted) ? wanted : "");
  const chosen = $derived(machines.filter(({ name }) => !only || name === only));
  const picked = $derived(readable(heard(chosen, hub.now)));
  const queue = $derived(jobs(picked));
  const running = $derived(queue.filter((job) => job.state !== "waiting"));
  const promised = $derived(running.reduce((sum, job) => sum + job.ram, 0));
  const used = $derived(running.reduce((sum, job) => sum + job.ram_used, 0));
  const isFleet = $derived(chosen.length > 1);
</script>

<Head title="Jobs">
  {#if machines.length > 1}
    <Choice
      label="Machine"
      options={[["", "All machines"], ...machines.map(({ name }) => [name, name] as const)]}
      bind:value={() => only, (only) => (wanted = only)}
    />
  {/if}
  {#snippet says()}
    {#if queue.length}<b>{running.length}</b> running{#if running.length}{isFleet ? ` on ${count(new Set(running.map((job) => job.machine)).size, "machine")}` : ""}, with <b>{size(promised)}</b> of RAM promised and <b>{size(used)}</b> used{/if}.
    <b>{queue.length - running.length}</b> waiting.{/if}
    <Silent machines={chosen} />
  {/snippet}
</Head>

{#if picked.length}
  <Queue machines={picked} {isFleet} />
{:else}
  <Unread isLinked={machines.length > 0} />
{/if}
{#if chosen.length}<Workers machines={chosen} />{/if}
{#if machines.length}<Ended machines={chosen} {only} isLast />{/if}
