<script lang="ts">
  import { short, size, span } from "../lib/comb.ts";
  import { byProject, ended, jobs } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "./Ago.svelte";
  import Choice from "./Choice.svelte";
  import Meter from "./Meter.svelte";
  import Name from "./Name.svelte";

  const STEP = 15;
  const KINDS = [["all", "All"], ["killed", "Killed"]] as const;

  let { machines }: { machines: Machine[] } = $props();

  let shown = $state(STEP);
  let kind = $state<"all" | "killed">("all");

  const isFleet = $derived(machines.length > 1);
  const queue = $derived(byProject(jobs(machines), (job) => job.folder));
  const over = $derived(ended(machines));
  const picked = $derived(over.filter((run) => kind === "all" || run.killed));
  const inside = (folder: string, project: string) => folder.slice(project.length).replace(/^(\.worktrees)?\//, "");
</script>

<section class="block jobs">
  <div class="over"><h2>Now</h2></div>
  {#each queue as [project, rows] (project)}
    <div class="group">
      <h3>{short(project)}</h3>
      <table class="cards">
        <tbody>
          {#each rows as job (`${job.machine} ${job.pid}`)}
            {const isWaiting = $derived(job.state === "waiting")}
            <tr>
              <td class="wrap"><strong>{job.program}</strong> <span>{inside(job.folder, project)}</span></td>
              {#if isFleet}<td><Name name={job.machine} /></td>{/if}
              <td><span class="dot {isWaiting ? 'new' : 'busy'}">{job.state}</span></td>
              <td class="wide">
                {#if isWaiting}
                  needs {job.why}
                {:else}
                  <div class="gauge">
                    <b>{size(job.ram_used)}</b><small>of {size(job.ram)}</small>
                    <Meter name="RAM of {job.program}" share={job.ram ? job.ram_used / job.ram : 0} />
                  </div>
                {/if}
              </td>
              <td class="age">{job.since ? span(hub.now - job.since) : ""}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {:else}
    <p class="none">No job runs or waits.</p>
  {/each}
</section>

<section class="block jobs">
  <div class="over">
    <h2>Ended in the last day</h2>
    <Choice
      label="Jobs shown"
      options={KINDS.map(([key, text]) => [key, text, key === "all" ? over.length : over.filter((run) => run.killed).length] as const)}
      bind:value={kind}
    />
  </div>
  {#if picked.length}
    <table class="cards">
      <thead>
        <tr>
          <th>Job</th>{#if isFleet}<th>Machine</th>{/if}<th>End</th><th>Most RAM used</th><th class="number">Ran</th>
          <th class="number">Ended</th>
        </tr>
      </thead>
      <tbody>
        {#each picked.slice(0, shown) as run}
          <tr>
            <td class="wrap"><strong>{run.program}</strong> <span>{short(run.project)}</span></td>
            {#if isFleet}<td><Name name={run.machine} /></td>{/if}
            <td><span class="dot {run.killed ? 'bad' : 'good'}">{run.killed ? "killed" : "ended"}</span></td>
            <td class="wide">
              <div class="gauge">
                <b>{size(run.peak)}</b><small>of {size(run.asked)}</small>
                <Meter name="RAM of {run.program}" share={run.asked ? run.peak / run.asked : 0} isLow={run.killed} />
              </div>
            </td>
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
