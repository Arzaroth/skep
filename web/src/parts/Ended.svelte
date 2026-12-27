<script lang="ts">
  import { short, span } from "../lib/comb.ts";
  import { ended } from "../lib/fleet.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "./Ago.svelte";
  import Asked from "./Asked.svelte";
  import Choice from "./Choice.svelte";
  import Name from "./Name.svelte";

  const STEP = 15;

  let { machines, isFleet }: { machines: Machine[]; isFleet: boolean } = $props();

  let shown = $state(STEP);
  let kind = $state<"all" | "killed">("all");

  const over = $derived(ended(machines));
  const killed = $derived(over.filter((run) => run.killed));
  const picked = $derived(kind === "killed" ? killed : over);
</script>

<section class="block">
  <div class="over">
    <h2>Ended in the last day</h2>
    {#if over.length}
      <Choice
        label="Jobs shown"
        options={[["all", "All", over.length], ["killed", "Killed", killed.length]] as const}
        bind:value={kind}
      />
    {/if}
  </div>
  {#if picked.length}
    <table class="rows queue">
      <thead>
        <tr>
          <th>Job</th>{#if isFleet}<th>Machine</th>{/if}<th>Most RAM used</th><th>End</th><th class="number">Ran</th>
          <th class="number">Ended</th>
        </tr>
      </thead>
      <tbody>
        {#each picked.slice(0, shown) as run}
          <tr>
            <td class="main"><strong>{run.program}</strong> <small>{short(run.project)}</small></td>
            {#if isFleet}<td><Name name={run.machine} /></td>{/if}
            <td class="wide"><Asked used={run.peak} asked={run.asked} look={run.killed ? "killed" : "spent"} /></td>
            <td class="state"><span class="dot {run.killed ? 'bad' : 'good'}">{run.killed ? "killed" : "ended"}</span></td>
            <td class="number" data-label="Ran">{span(run.seconds)}</td>
            <td class="age"><Ago at={run.at} /></td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if picked.length > shown}
      <button class="more" onclick={() => (shown += STEP * 2)}>Show {Math.min(STEP * 2, picked.length - shown)} more</button>
    {/if}
  {:else}
    <p class="none">{kind === "killed" ? "No job was killed." : "No job ended."}</p>
  {/if}
</section>
