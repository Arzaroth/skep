<script lang="ts">
  import ActionButton from "./ActionButton.svelte";
  import { enabled } from "../lib/actions.svelte.ts";
  import { short, span } from "../lib/comb.ts";
  import { jobs, projectOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Asked from "./Asked.svelte";
  import Name from "./Name.svelte";

  interface Props {
    machines: Machine[];
    isFleet: boolean;
    hasComb?: boolean;
    isOld?: boolean;
  }
  let { machines, isFleet, hasComb = false, isOld = false }: Props = $props();

  const queue = $derived(jobs(machines).toSorted((a, b) => Number(a.state === "waiting") - Number(b.state === "waiting")));
  function canStop(job: (typeof queue)[number]) {
    return job.started != null && (job.state === "waiting" || job.state === "running") && enabled(job.machine);
  }
  const controls = $derived(!isOld && queue.some(canStop));
  const branch = (folder: string) => folder.slice(projectOf(folder).length).replace(/^\/?(\.worktrees)?\//, "");
</script>

{#if queue.length}
  <table class="rows queue">
    <thead>
      <tr><th>Job</th>{#if isFleet}<th>Machine</th>{/if}<th>RAM</th><th>State</th><th class="number">For</th>{#if controls}<th>Action</th>{/if}</tr>
    </thead>
    <tbody>
      {#each queue as job (`${job.machine} ${job.pid} ${job.started}`)}
        {const key = $derived(`${job.machine} ${job.pid}`)}
        {const isWaiting = $derived(job.state === "waiting")}
        <tr
          class={{ picked: hub.pointed === key }}
          onpointerenter={() => (hub.pointed = isWaiting ? null : key)}
          onpointerleave={() => (hub.pointed = null)}
          onfocusin={() => (hub.pointed = isWaiting ? null : key)}
          onfocusout={() => (hub.pointed = null)}
        >
          <td class="main">
            {#if !hasComb || isWaiting}<strong>{job.program}</strong>{:else}<button class="find-job" title="Show its RAM" onclick={() => (hub.pointed = key)}>{job.program}</button>{/if}
            <small>{short(projectOf(job.folder))}{branch(job.folder) ? `, ${branch(job.folder)}` : ""}</small>
          </td>
          {#if isFleet}<td><Name name={job.machine} /></td>{/if}
          <td class="wide"><Asked used={isWaiting ? 0 : job.ram_used} asked={job.ram} look={isWaiting ? "waiting" : "job"} /></td>
          <td class="state">
            <span class="dot {isWaiting ? 'new' : 'busy'}">{job.state}</span>
            {#if isWaiting && job.why}<small class="why">needs {job.why}</small>{/if}
          </td>
          <td class="age">{job.since ? span(hub.now - job.since) : ""}</td>
          {#if controls}
            <td class="job-action">
              {#if canStop(job)}
                <ActionButton label={isWaiting ? "Cancel" : "Stop"} target={{
                  machine: job.machine, kind: isWaiting ? "cancel" : "stop", pid: job.pid, started: job.started!, program: job.program,
                }} />
              {/if}
            </td>
          {/if}
        </tr>
      {/each}
    </tbody>
  </table>
{:else}
  <p class="none">{isOld ? "Its last report had no job." : "No job runs or waits."}</p>
{/if}
