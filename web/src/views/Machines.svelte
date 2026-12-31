<script lang="ts">
  import { KEY, short, size } from "../lib/comb.ts";
  import { freeForJobs, graphics, platformName, STATES, percent, readable, stateOf, systemDisk } from "../lib/fleet.ts";
  import { HEIGHT, WIDTH, highest, trace } from "../lib/chart.ts";
  import { columns as headings, compareMachines, summary, type Column, type Grouping, type Order } from "../lib/comparison.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { machinePath } from "../lib/route.ts";
  import type { State } from "../lib/types.ts";
  import AddMachine from "../parts/AddMachine.svelte";
  import Ago from "../parts/Ago.svelte";
  import Badge from "../parts/Badge.svelte";
  import Comb from "../parts/Comb.svelte";
  import Head from "../parts/Head.svelte";
  import Limits from "../parts/Limits.svelte";
  import { layout, saveLayout, type Layout } from "../lib/look.ts";
  import { router } from "../lib/router.svelte.ts";
  import Choice from "../parts/Choice.svelte";
  import MachineDetails from "../parts/MachineDetails.svelte";
  import Load from "../parts/Load.svelte";
  import Queue from "../parts/Queue.svelte";
  import Reserved from "../parts/Reserved.svelte";
  import StateDot from "../parts/StateDot.svelte";
  import Unread from "../parts/Unread.svelte";

  let { state: snapshot }: { state: State } = $props();

  let mode = $state<Layout>(layout());
  let expanded = $state<string | null>(null);
  const rank = (name: string) => Number(!!hub.looks.get(name)?.favourite);
  const machines = $derived(snapshot.machines.toSorted((a, b) => rank(b.name) - rank(a.name)));
  const comparison = $derived(router.path === "/machines");
  function choose(value: Layout) {
    mode = value;
    saveLayout(value);
  }
  let query = $state("");
  let status = $state("");
  let platform = $state("");
  let grouping = $state<Grouping>("group");
  let order = $state<Order | null>(null);
  const keys = Object.keys(headings) as Column[];
  const systems = $derived([...new Set(machines.map(machine => platformName(machine.report)))].sort());
  const grouped = $derived(grouping === "platform" || (grouping === "group" && machines.some(m => hub.looks.get(m.name)?.group)));
  const groups = $derived(compareMachines(machines, hub.looks, hub.now, query, status, platform, grouping, order));
  const fleet = $derived(summary(machines, hub.now));
  const counted = $derived(fleet.current);

  function sort(by: Column) {
    order = { by, descending: order?.by === by ? !order.descending : by !== "name" };
  }

  const most = $derived(Math.max(0, ...readable(machines).map(({ report }) => report.ram_total)));
  const rows = $derived(most / hub.cell > 72 ? 4 : 3);
  const columns = $derived(Math.ceil(most / hub.cell / rows));
</script>

{#snippet identity(machine: State["machines"][number])}
  <a class="who" href={machinePath(machine.name)}>
    <Badge name={machine.name} size="large" /><span>{machine.name}{rank(machine.name) ? " ★" : ""}
      {#if hub.looks.get(machine.name)?.role}<span class="role">{hub.looks.get(machine.name)?.role}</span>{/if}
    </span>
  </a>
{/snippet}

{#snippet toggle(name: string)}
  <button class="reveal" aria-label="Details for {name}" aria-expanded={expanded === name}
    onclick={() => (expanded = expanded === name ? null : name)}>
    {expanded === name ? "Hide" : "Details"}
  </button>
{/snippet}

{#snippet trend(name: string)}
  {const past = $derived(hub.past(name))}
  {#if past?.history && !past.lost}
    {const points = $derived(past.history.points.map(point => point?.processor ?? null))}
    {const peak = $derived(highest(points))}
    {#if peak !== null}
      <svg class="trend tint-{hub.looks.get(name)?.tint ?? 1}" viewBox="0 0 {WIDTH} {HEIGHT}" preserveAspectRatio="none"
        role="img" aria-label="CPU over {hub.hours} {hub.hours === 1 ? "hour" : "hours"}, peak {percent(peak)}">
        <title>CPU over {hub.hours} {hub.hours === 1 ? "hour" : "hours"}, peak {percent(peak)}</title>
        <path d={trace(points)} vector-effect="non-scaling-stroke" />
      </svg>
    {/if}
  {/if}
{/snippet}

{#snippet comparisonRows(machines: State["machines"])}
  {#if mode === "grid"}
    <div class="machine-grid">
      {#each machines as machine (machine.name)}
        {const report = $derived(machine.report)}
        {const own = $derived(stateOf(machine, hub.now))}
        <article class={{ old: own === "silent" }}>
          <div class="over">{@render identity(machine)}{@render toggle(machine.name)}</div>
          <div class="status"><StateDot state={own} />{#if report}<Ago at={machine.seen} />{/if}</div>
          {#if report && !report.error}
            <p class="room"><b>{size(freeForJobs(report, hub.now))}</b> {own === "silent" ? "free at last report" : "free for jobs"}</p>
            <Comb name={machine.name} {report} {rows} {columns} />
            <div class="counts">
              <span>{report.jobs.filter((job) => job.state === "running").length} running</span>
              <span>{report.jobs.filter((job) => job.state === "waiting").length} waiting</span>
              <span>CPU {percent(report.processor)}</span>
              {@render trend(machine.name)}
            </div>
            <div class="sensors">
              {#if report.vitals?.connection}<span>{report.vitals.connection}</span>{/if}
              {#if report.vitals?.cpu_c != null}<span>CPU {report.vitals.cpu_c} °C</span>{/if}
              {#if report.vitals?.gpu_c != null}<span>GPU {report.vitals.gpu_c} °C</span>{/if}
              {#if report.vitals?.t3}<span>T3 {report.vitals.t3.running} running, {report.vitals.t3.waiting} waiting</span>{/if}
            </div>
            {#if expanded !== machine.name}<Reserved {machine} />{/if}
          {:else}
            <p class={{ error: !!report }}>{report?.error ?? "It has not reported yet."}</p>
          {/if}
          {#if expanded === machine.name}<MachineDetails {machine} old={own === "silent"} />{/if}
        </article>
      {/each}
    </div>
  {:else}
  <div class="compare-scroll">
  <table class="machines">
    <thead>
      <tr>
        {#each keys as key}
          <th class={{ number: key !== "name" && key !== "ram" }} aria-sort={order?.by === key ? (order.descending ? "descending" : "ascending") : undefined}>
            <button class="sort" onclick={() => sort(key)}>{headings[key]}{#if order?.by === key}{order.descending ? " ↓" : " ↑"}{/if}</button>
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each machines as machine (machine.name)}
        {const report = $derived(machine.report)}
        {const own = $derived(stateOf(machine, hub.now))}
        <tr class={{ old: own === "silent" }}>
          <td class="main">
            {@render identity(machine)}
            <div class="statusline">
              <StateDot state={own} />{#if report}<Ago at={machine.seen} />{/if}
            </div>
            <div class="statusline">
              {#if report?.vitals?.connection}<span>{report.vitals.connection}</span>{/if}
              {@render toggle(machine.name)}
            </div>
          </td>
          {#if report && !report.error}
            {const card = $derived(graphics(report))}
            {const disk = $derived(systemDisk(report.disks))}
            {const isLow = $derived(!!disk && disk.free < (disk.kept ?? report.disk_kept))}
            <td class="wide"><Comb name={machine.name} {report} {rows} {columns} />{#if expanded !== machine.name}<Reserved {machine} />{/if}</td>
            <td class="number" data-label="Free for jobs">
              <b>{size(freeForJobs(report, hub.now))}</b><small>of {size(report.ram_total)}</small>
            </td>
            <td class="number" data-label="Processor">
              <b>{percent(report.processor)}</b>
              {@render trend(machine.name)}
              <small>{report.threads} threads{#if report.vitals?.cpu_c != null} · {report.vitals.cpu_c} °C{/if}</small>
            </td>
            <td class="number work" data-label="Jobs">
              <b>{report.jobs.filter(job => job.state === "running").length} running</b>
              <small>{report.jobs.filter(job => job.state === "waiting").length} waiting</small>
              {#if report.vitals?.t3}
                <small>T3 {report.vitals.t3.running} running</small>
                <small>{report.vitals.t3.waiting} waiting</small>
              {/if}
            </td>
            <td class="number" data-label="GPU memory">
              {#if card}<b>{size(card.free)}</b><small>free of {size(card.total)}</small>{:else}<small>No GPU</small>{/if}
              {#if report.vitals?.gpu_c != null}<small>{report.vitals.gpu_c} °C</small>{/if}
            </td>
            <td class={["number", { low: isLow }]} data-label="System disk">
              {#if disk}
                <b>{size(disk.free)}</b><small>{isLow ? `under ${size(disk.kept ?? report.disk_kept)}` : "free"}</small>
              {:else}
                <small>None read</small>
              {/if}
            </td>
          {:else}
            <td class="wide" colspan={keys.length - 1}>
              {#if report}<span class="error">{report.error}</span>{:else}<span class="none">It has not reported yet.</span>{/if}
            </td>
          {/if}
        </tr>
        {#if expanded === machine.name}
          <tr class="expanded"><td class="wide" colspan={keys.length}><MachineDetails {machine} old={own === "silent"} /></td></tr>
        {/if}
      {/each}
    </tbody>
  </table>
  </div>
  {/if}
{/snippet}

<Head title={machines.length ? (comparison ? "Machines" : "Overview") : "No machine is linked yet"}>
    <AddMachine />
    {#snippet says()}
      {#if counted.length}
        <b>{size(fleet.free)}</b> free for jobs · <b>{fleet.threads}</b> CPU threads ·
        <b>{fleet.running}</b> running · <b>{fleet.waiting}</b> waiting
        <br /><b>{fleet.ready}</b> {fleet.ready === 1 ? "worker" : "workers"} ready{#if fleet.ready} · largest job by RAM <b>{size(fleet.largest)}</b>{/if}.
      {/if}
      {#if counted.length < machines.length}<strong class="error">{counted.length} of {machines.length} machines could be read.</strong>{/if}
    {/snippet}
</Head>

{#if machines.length === 0}
  <p class="none">Add a machine to get a setup command for Linux or macOS.</p>
{:else}
  <div class={["home", { comparison }]}>
    <section class="fleet">
      <div class="over view-mode">
        <h2>{comparison ? "Compare" : "Machines"}</h2>
        <Choice label="Machine layout" options={[["grid", "Grid"], ["list", "List"]] as const} bind:value={() => mode, choose} />
      </div>
      <div class="finder">
        <input type="search" aria-label="Find machines" placeholder="Find machines" bind:value={query} />
        <select aria-label="Machine status" bind:value={status}>
          <option value="">All statuses</option>
          <option value="worker">Ready worker</option>
          {#each Object.entries(STATES) as [key, label]}<option value={key}>{key === "ready" ? "Idle" : label}</option>{/each}
        </select>
        <select aria-label="Platform" bind:value={platform}>
          <option value="">All platforms</option>
          {#each systems as system}<option value={system}>{system}</option>{/each}
        </select>
        <select aria-label="Group machines" bind:value={grouping}>
          <option value="group">By group</option>
          <option value="platform">By platform</option>
          <option value="none">No groups</option>
        </select>
        <select aria-label="Sort machines" value={order?.by ?? ""} onchange={(event) => {
          const key = event.currentTarget.value as Column;
          if (key) sort(key);
          else order = null;
        }}>
          <option value="">Favourites first</option>
          {#each keys as key}<option value={key}>{headings[key]}</option>{/each}
        </select>
        {#if order}<button aria-label="Reverse order" onclick={() => order && sort(order.by)}>{order.descending ? "↓" : "↑"}</button>{/if}
      </div>
      {#each groups as group (group.key)}
        {#if grouped}
          {const total = $derived(summary(group.rows, hub.now))}
          <details open>
            <summary>
              <strong>{group.key || "Ungrouped"}</strong>
              <span>{total.current.length}/{group.rows.length} reporting{#if total.current.length} · {size(total.free)} free for jobs{/if}</span>
            </summary>
            {@render comparisonRows(group.rows)}
          </details>
        {:else}
          {@render comparisonRows(group.rows)}
        {/if}
      {:else}
        <p class="none">No machines match these filters.</p>
      {/each}
      {#if groups.length && readable(machines).length}
        <ul class="key" aria-label="What the hexagons show">
          <li>One hexagon is {size(hub.cell)}</li>
          {#each KEY as { looks, name } (name)}
            <li>{#each looks as look}<i class={look}></i>{/each}{name}</li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="attention">
      <div class="over"><h2>Needs a look</h2></div>
      {#if snapshot.attention.length}
        <ul class="alerts">
          {#each snapshot.attention as alert}
            <li class={{ urgent: alert.is_urgent }}>
              {#if alert.machine}<a href={machinePath(alert.machine)}>{alert.title}</a>{:else}<strong>{alert.title}</strong>{/if}
              <Ago at={alert.since} />
              <span>{short(alert.detail)}</span>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="none">Nothing needs you.</p>
      {/if}
    </section>

    <section class="now">
      <div class="over"><h2><a href="/jobs">Jobs</a></h2></div>
      {#if counted.length}<Queue machines={counted} isFleet={machines.length > 1} />{:else}<Unread isLinked />{/if}
    </section>

    <div class="quotas"><Limits machines={snapshot.machines} /></div>

    <div class="load"><Load machines={snapshot.machines} /></div>
  </div>
{/if}

<style>
  .finder, .sensors { display: flex; align-items: center; flex-wrap: wrap; gap: .45rem; color: var(--soft); font-size: .9rem; }
  .finder { margin-bottom: 1rem; }
  .finder input { flex: 1 1 9rem; min-width: 0; color: var(--ink); }
  .finder select { padding-inline: .5rem; }
  .machines .main .who { min-width: 11rem; }
  .statusline { display: flex; gap: .6rem; align-items: center; margin-left: 2.6rem; color: var(--soft); font-size: .87rem; }
  .machines .main .statusline :global(.reveal) { margin: 0; padding: .2rem 0; background: none; text-decoration: underline; text-underline-offset: .2em; }
  .machines .main .statusline :global(.reveal:hover) { color: var(--ink); }
  .role { display: block; font-size: .87rem; font-weight: 400; color: var(--soft); }
  details { margin-bottom: .8rem; }
  summary { cursor: pointer; background: var(--raised); padding: .6rem .8rem; border-radius: var(--round); overflow-wrap: anywhere; }
  summary span { color: var(--soft); margin-left: .8rem; font-size: .93rem; }
  .sort { background: transparent; padding: .25rem 0; }
  .sort:hover, th[aria-sort] .sort { color: var(--honey-ink); text-decoration: underline; text-underline-offset: .3em; }
  .trend { display: block; width: 5.5rem; max-width: 100%; height: 1.4rem; overflow: visible; margin: .25rem 0 .25rem auto; }
  .trend path { stroke: var(--tint); stroke-width: 1.6; stroke-linejoin: round; stroke-linecap: round; fill: none; }
  .old .trend { opacity: .5; }
  .sensors { column-gap: .85rem; }
  .counts { flex-wrap: wrap; }
  .counts .trend { margin-left: 0; }
  .machines :is(th, td):not(:last-child) { padding-right: .8rem; }
  .machines td.wide :global(.comb) { min-width: 7rem; }
  @media (width < 48rem) {
    .machines .main .who { min-width: 0; }
    .statusline { margin-left: 0; }
    .finder input { flex-basis: 100%; }
    .finder select { flex: 1 1 40%; }
    .machines tr:not(.expanded) { grid-template-columns: repeat(3, minmax(0, 1fr)); }
    .machines :is(th, td):not(:last-child) { padding-right: 0; }
    .trend { margin-left: 0; }
    .work { grid-row: span 2; }
  }
  @media (width < 24rem) {
    .machines tr:not(.expanded) { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
</style>
