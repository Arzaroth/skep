<script lang="ts">
  import { short, size, span } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Report } from "../lib/types.ts";
  import Ago from "./Ago.svelte";

  let { report }: { report: Report } = $props();
</script>

<div class="block jobs">
  <div class="over"><h2>Jobs</h2></div>
  {#if report.jobs.length}
    <table>
      <tbody>
        {#each report.jobs as job}
          <tr class={job.state}>
            <td class="state">{job.state}</td>
            <td><strong>{job.program}</strong> <span>{short(job.folder)}</span></td>
            <td>{job.state === "waiting" ? `needs ${job.why}` : `${size(job.ram_used)} of ${size(job.ram)}`}</td>
            <td class="age">{job.since ? span(hub.now - job.since) : ""}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p class="none">No job runs or waits.</p>
  {/if}
  {#if report.ended.length}
    <details>
      <summary>{report.ended.length} ended in the last day</summary>
      <table>
        <tbody>
          {#each report.ended as run}
            <tr class={run.killed ? "killed" : "done"}>
              <td class="state">{run.killed ? "killed" : "ended"}</td>
              <td><strong>{run.program}</strong> <span>{short(run.project)}</span></td>
              <td>{size(run.peak)} of {size(run.asked)}, ran {span(run.seconds)}</td>
              <td class="age"><Ago at={run.at} /></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </details>
  {/if}
</div>
