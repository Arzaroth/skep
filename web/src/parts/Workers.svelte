<script lang="ts">
  import ActionButton from "./ActionButton.svelte";
  import { enabled } from "../lib/actions.svelte.ts";
  import { size } from "../lib/comb.ts";
  import { availability, platformName, currentReport, count, freeForJobs, type Availability } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "./Ago.svelte";
  import Choice from "./Choice.svelte";
  import PlacementSettings from "./PlacementSettings.svelte";
  import SharingSettings from "./SharingSettings.svelte";
  import Name from "./Name.svelte";
  import Reserved from "./Reserved.svelte";

  let { machines }: { machines: Machine[] } = $props();

  const labels = {
    ready: "Ready", busy: "Busy", reserved: "Reserved", paused: "Paused", unavailable: "Unavailable", local: "Local only",
  } satisfies Record<Availability, string>;
  const keys = Object.keys(labels) as Availability[];
  let placement: PlacementSettings;
  let editor: SharingSettings;
  let wanted = $state<Availability | "all">("all");
  const rows = $derived(machines.map((machine) => ({ machine, state: availability(machine, hub.now) })));
  const choices = $derived(keys.map((key) => [key, labels[key], rows.filter(({ state }) => state === key).length] as const));
  const shown = $derived(rows.filter(({ state }) => wanted === "all" || wanted === state));
</script>

<section class="block">
  <div class="over">
    <h2>Workers</h2>
    <Choice label="Worker availability" options={[["all", "All", rows.length], ...choices]} bind:value={wanted} />
  </div>
  {#if shown.length}
    <table class="rows">
      <thead>
        <tr><th>Machine</th><th>State</th><th>Projects accepted</th><th>Per job</th><th class="number">RAM free for jobs</th><th>Remote jobs</th></tr>
      </thead>
      <tbody>
        {#each shown as { machine, state } (machine.name)}
          {const report = $derived(machine.report)}
          {const takes = $derived(report?.takes)}
          <tr>
            <td>
              <Name name={machine.name} />
              <div class="none">{platformName(report)}</div>
            </td>
            {#if !report || state === "unavailable"}
              <td colspan="4" class="none">
                {#if !report}No report yet{:else if report.error}<span class="error">{report.error}</span>{:else if currentReport(machine, hub.now)}Requires AC power ({report.power?.source ?? "unknown"}){:else}Last report <Ago at={machine.seen} />{/if}
              </td>
            {:else}
              <td>
                {#if state === "reserved"}<Reserved {machine} />
                {:else if state === "local"}Local only
                {:else}<span class="dot {state}">{labels[state]}</span>{/if}
              </td>
              {#if takes?.projects.length}
                <td data-label="Projects">{takes.projects.map((project) => project === "*" ? "All projects" : project).join(", ")}</td>
                <td data-label="Per job">
                  {count(Math.min(report.threads, takes.cpus ?? report.threads), "thread")}{takes.ram != null ? `, ${size(takes.ram)} max` : ""}
                </td>
              {:else}
                <td colspan="2" class="none">Takes no remote jobs</td>
              {/if}
              <td class="number" data-label="RAM free for jobs"><b>{size(freeForJobs(report, hub.now))}</b></td>
            {/if}
            <td>
              {#if machine.sharing === null}
                <span class="none">Report only</span>
              {:else}
                {#if machine.sharing?.disabled}<b>Sharing off</b>{/if}
                {#if machine.sharing}
                  <button onclick={() => editor.open(machine)} aria-label={"Settings for " + machine.name}>Settings</button>
                {/if}
                {#if machine.placement}
                  <button onclick={() => placement.open(machine)} aria-label={"Placement from " + machine.name}>Placement</button>
                  {#if machine.placement.enabled && !machine.sharing?.disabled}
                    <div class="none">CPU → {machine.placement.balance ? "Most free RAM" : machine.placement.workers.join(" → ")}</div>
                  {/if}
                {/if}
                {#if takes?.projects.length && enabled(machine.name) && report}
                  <ActionButton label={report.paused ? "Resume" : "Pause"}
                    target={{ machine: machine.name, kind: report.paused ? "resume" : "pause" }} />
                {/if}
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p class="none">No machine matches this filter.</p>
  {/if}
  <p class="about none">Ready workers have RAM to spare and no running or waiting jobs. Each job still has to fit.</p>
</section>
<SharingSettings bind:this={editor} />
<PlacementSettings bind:this={placement} />
