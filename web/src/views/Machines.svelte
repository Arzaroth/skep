<script lang="ts">
  import { size } from "../lib/comb.ts";
  import { graphics, stateOf, systemDisk } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { machinePath } from "../lib/route.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Badge from "../parts/Badge.svelte";
  import Gauge from "../parts/Gauge.svelte";
  import Head from "../parts/Head.svelte";
  import Load from "../parts/Load.svelte";
  import StateDot from "../parts/StateDot.svelte";

  let { machines }: { machines: Machine[] } = $props();
</script>

<Head title="Machines" />

{#if machines.length === 0}
  <p class="none">No machine is linked yet.</p>
{:else}
  <div class="scroll">
    <table class="cards">
      <thead>
        <tr>
          <th>Machine</th><th>Processor</th><th>RAM</th><th>GPU memory</th><th>System disk</th><th>Jobs</th>
          <th class="number">Read</th>
        </tr>
      </thead>
      <tbody>
        {#each machines as machine (machine.name)}
          {const report = $derived(machine.report)}
          {const state = $derived(stateOf(machine, hub.now))}
          {const tint = $derived(`tint-${hub.looks.get(machine.name)?.tint ?? 1}`)}
          <tr class={{ old: state === "silent" }}>
            <td>
              <a class="who" href={machinePath(machine.name)}>
                <Badge name={machine.name} size="large" />
                <span class="named">{machine.name}<StateDot {state} /></span>
              </a>
            </td>
            {#if report && !report.error}
              {const card = $derived(graphics(report))}
              {const disk = $derived(systemDisk(report.disks))}
              {const waiting = $derived(report.jobs.filter((job) => job.state === "waiting").length)}
              <td data-label="Processor">
                <Gauge name="Processor" share={report.processor} peak={machine.peak?.processor} {tint} />
              </td>
              <td data-label="RAM">
                <Gauge
                  name="RAM"
                  share={1 - report.ram_free / report.ram_total}
                  peak={machine.peak?.ram}
                  isLow={report.ram_free < report.ram_kept}
                  {tint}
                />
              </td>
              <td data-label="GPU memory">
                {#if card}
                  <Gauge name="GPU memory" share={card.share} peak={machine.peak?.vram} {tint} />
                {:else}
                  <span>No GPU</span>
                {/if}
              </td>
              <td data-label="System disk">
                {#if disk}
                  <Gauge
                    name="Disk {disk.folder}"
                    share={1 - disk.free / disk.total}
                    text={size(disk.free)}
                    note="free"
                    isLow={disk.free < (disk.kept ?? report.disk_kept)}
                    {tint}
                  />
                {:else}
                  <span>None read</span>
                {/if}
              </td>
              <td class="tight" data-label="Jobs">
                {report.jobs.length - waiting} running{#if waiting}<br /><span>{waiting} waiting</span>{/if}
              </td>
            {:else}
              <td class="wide" colspan="5">
                {#if report}<span class="error">{report.error}</span>{:else}<span>It has not reported yet.</span>{/if}
              </td>
            {/if}
            <td class="age">{#if report}<Ago at={machine.seen} />{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <p class="none more">Peaks are the highest use of the last hour.</p>
  <Load {machines} />
{/if}
