<script lang="ts">
  import { KEY, size } from "../lib/comb.ts";
  import { count, disks, ended, heard, jobs, memory, percent, readable, space, stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { dollars } from "../lib/money.ts";
  import { services } from "../lib/services.ts";
  import { quotas, readings } from "../lib/tools.ts";
  import type { State } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Attention from "../parts/Attention.svelte";
  import Cells from "../parts/Cells.svelte";
  import Comb from "../parts/Comb.svelte";
  import Head from "../parts/Head.svelte";
  import Icon from "../parts/Icon.svelte";
  import Load from "../parts/Load.svelte";
  import Name from "../parts/Name.svelte";
  import Ring from "../parts/Ring.svelte";
  import Stat from "../parts/Stat.svelte";
  import StateDot from "../parts/StateDot.svelte";

  let { state }: { state: State } = $props();

  const machines = $derived(state.machines);
  const states = $derived(machines.map((machine) => ({ name: machine.name, state: stateOf(machine, hub.now) })));
  const isOn = (name: string) => ["ready", "busy", "reserved"].includes(name);
  const reporting = $derived(states.filter(({ state }) => isOn(state)).length);
  const cells = $derived(
    states.map(({ name, state }) => ({ look: `tint-${hub.looks.get(name)?.tint ?? 1}`, isOn: isOn(state) })),
  );
  const counted = $derived(heard(machines, hub.now));
  const queue = $derived(jobs(counted));
  const waiting = $derived(queue.filter((job) => job.state === "waiting").length);
  const ram = $derived(memory(counted));
  const all = $derived(disks(counted));
  const disk = $derived(space(all));
  const low = $derived(all.filter(({ isLow }) => isLow).length);
  const rows = $derived(quotas(readings(machines, "TokenGauge")));
  const spent = (key: "today_usd" | "monthly_usd") => rows.reduce((sum, { cost }) => sum + (cost?.[key] ?? 0), 0);
  const split = (bytes: number) => size(bytes).split(" ") as [string, string];
</script>

<Head title="Overview" />

{#if machines.length === 0}
  <h2>No machine is linked yet</h2>
  <ol class="steps">
    <li>Here, run <code>skep hub add &lt;name></code> to get a token.</li>
    <li>On that machine, run <code>skep join {location.origin}</code> and give it the token.</li>
    <li>Then keep <code>skep agent</code> running there.</li>
  </ol>
{:else}
  <div class="strip">
    <Stat
      label="Machines"
      icon="machines"
      href="/machines"
      value={String(reporting)}
      of="/ {machines.length}"
      note="reporting now"
      isBad={reporting < machines.length}
    >
      <Cells {cells} />
    </Stat>
    <Stat
      label="Jobs"
      icon="jobs"
      href="/jobs"
      value={String(queue.length - waiting)}
      of="running"
      note="{waiting} waiting, {ended(counted).length} ended in a day"
    />
    {#if ram.total}
      {const [value, unit] = $derived(split(ram.free))}
      <Stat label="RAM free" icon="models" href="/machines" {value} of={unit} note="of {size(ram.total)}">
        <Ring name="RAM used" share={1 - ram.free / ram.total} />
      </Stat>
    {/if}
    {#if disk.total}
      {const [value, unit] = $derived(split(disk.free))}
      <Stat
        label="Disk free"
        icon="storage"
        href="/storage"
        {value}
        of={unit}
        note={low ? `${count(low, "disk")} low` : `of ${size(disk.total)}`}
        isBad={low > 0}
      >
        <Ring name="Disk used" share={1 - disk.free / disk.total} />
      </Stat>
    {/if}
    {#if rows.length}
      <Stat
        label="Usage this month"
        icon="quotas"
        href="/quotas"
        value={dollars(spent("monthly_usd"))}
        note="{dollars(spent('today_usd'))} today, at API prices"
      />
    {/if}
  </div>

  <div class="pair">
    <Load {machines} />
    <Attention alerts={state.attention} />
  </div>

  <section class="block">
    <div class="over"><h2>Memory</h2></div>
    <div class="combs">
      {#each machines as machine, index (machine.name)}
        {const report = $derived(machine.report)}
        {const own = $derived(states[index]?.state ?? "new")}
        <article class={["brief", { old: own === "silent" }]}>
          <div class="over"><h2><Name name={machine.name} /></h2><StateDot state={own} /></div>
          {#if !report}
            <p class="none">It has not reported yet.</p>
          {:else if report.error}
            <p class="error">{report.error}</p>
          {:else}
            <Comb name={machine.name} {report} isBrief />
            <p>{size(report.ram_free)} free of {size(report.ram_total)}, {percent(report.processor)} of the processor</p>
          {/if}
        </article>
      {/each}
    </div>
    {#if readable(machines).length}
      <ul class="key" aria-label="What the hexagons show">
        {#each KEY as { looks, name } (name)}
          <li>{#each looks as look}<i class={look}></i>{/each}<span>{name}</span></li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="block">
    <div class="over"><h2>Services</h2></div>
    <table class="cards">
      <tbody>
        {#each services(machines, hub.setups, hub.setupsLost, hub.now) as service (service.name)}
          <tr>
            <td><span class="who"><Icon name={service.page} />{service.name}</span></td>
            <td><span class="dot {service.state}">{service.says}</span></td>
            <td><b>{service.figure}</b> <span>{service.what}</span></td>
            <td class="wide"><a href="/{service.page}">{service.link}</a></td>
            <td class="age">{#if service.at}<Ago at={service.at} />{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/if}
