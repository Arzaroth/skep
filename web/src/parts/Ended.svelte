<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { short, span } from "../lib/comb.ts";
  import { EndedJobs } from "../lib/ended.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "./Ago.svelte";
  import Asked from "./Asked.svelte";
  import Choice from "./Choice.svelte";
  import Name from "./Name.svelte";

  let { machines, only, isLast }: { machines: Machine[]; only: string; isLast: boolean } = $props();

  const past = new EndedJobs();
  let kind = $state<"all" | "killed">("all");
  let button = $state<HTMLButtonElement>();

  const newest = $derived(machines.map(({ report }) => report?.ended.map(({ at }) => at).join()).join());
  const list = $derived(past.list?.jobs ?? []);

  $effect(() => {
    void newest;
    const [machine, killed] = [only, kind === "killed"];
    untrack(() => past.open(machine, killed));
  });
  onDestroy(() => past.close());

  $effect(() => {
    void past.list;
    if (!button || !isLast || past.lost) return;
    const seen = new IntersectionObserver(([entry]) => entry?.isIntersecting && past.more(), { rootMargin: "600px" });
    seen.observe(button);
    return () => seen.disconnect();
  });
</script>

<section class="block">
  <div class="over">
    <h2>Ended jobs</h2>
    <Choice label="Jobs shown" options={[["all", "All"], ["killed", "Killed"]] as const} bind:value={kind} />
  </div>
  {#if past.lost}<p class="error" role="status">{past.lost}. {past.list ? "This list is old." : ""} <button disabled={past.isReading} onclick={past.again}>Try again</button></p>{/if}
  {#if list.length}
    <table class="rows queue">
      <thead>
        <tr>
          <th>Job</th>{#if !only}<th>Machine</th>{/if}<th>Most RAM used</th><th>End</th><th class="number">Ran</th>
          <th class="number">Ended</th>
        </tr>
      </thead>
      <tbody>
        {#each list as { at, machine, run }}
          {#if run}
            <tr>
              <td class="main"><strong>{run.program}</strong> <small>{short(run.project)}</small></td>
              {#if !only}<td><Name name={machine} /></td>{/if}
              <td class="wide"><Asked used={run.peak} asked={run.asked} look={run.killed ? "killed" : "spent"} /></td>
              <td class="state"><span class="dot {run.killed ? 'bad' : 'good'}">{run.killed ? "killed" : "ended"}</span></td>
              <td class="number" data-label="Ran">{span(run.seconds)}</td>
              <td class="age"><Ago {at} /></td>
            </tr>
          {:else}
            <tr><td class="wide none" colspan={only ? 5 : 6}>Some jobs of {machine} may be missing here. More ended than one report can hold.</td></tr>
          {/if}
        {/each}
      </tbody>
    </table>
    {#if past.list?.next}
      <button class="more" bind:this={button} disabled={past.isReading} onclick={() => past.more()}>Show older jobs</button>
    {:else}
      <p class="none">That is all the hub has. It keeps ended jobs for 30 days.</p>
    {/if}
  {:else if past.list}
    <p class="none">{kind === "killed" ? "No job was killed" : "No job ended"} in the last 30 days.</p>
  {:else if !past.lost}
    <p class="none">Reading.</p>
  {/if}
</section>
