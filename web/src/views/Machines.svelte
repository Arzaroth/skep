<script lang="ts">
  import { KEY, short, size } from "../lib/comb.ts";
  import { freeForJobs, graphics, platformName, STATES, percent, readable, stateOf, systemDisk } from "../lib/fleet.ts";
  import { HEIGHT, WIDTH, highest, trace } from "../lib/chart.ts";
  import { columns as headings, compareMachines, summary, type Column, type Grouping, type Order } from "../lib/comparison.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { machinePath } from "../lib/route.ts";
  import type { State } from "../lib/types.ts";
  import Area from "../parts/Area.svelte";
  import AddMachine from "../parts/AddMachine.svelte";
  import Ago from "../parts/Ago.svelte";
  import Badge from "../parts/Badge.svelte";
  import Comb from "../parts/Comb.svelte";
  import FleetMemory from "../parts/FleetMemory.svelte";
  import Icon from "../parts/Icon.svelte";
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
  let controls = $state(false);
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
  const hasT3 = $derived(machines.some(m => m.report?.vitals?.t3));
  const counted = $derived(fleet.current);

  const quick = $derived([
    ["", "All", machines.length],
    ["worker", "Ready workers", fleet.ready],
    ["busy", "Busy", machines.filter(machine => stateOf(machine, hub.now) === "busy").length],
    ["silent", "Silent", machines.filter(machine => stateOf(machine, hub.now) === "silent").length],
  ] as const);
  const filtered = $derived(query || platform || grouping !== "group" || !quick.some(([key]) => status === key));

  function sort(by: Column) {
    order = { by, descending: order?.by === by ? !order.descending : by !== "name" };
  }

  const most = $derived(Math.max(0, ...readable(machines).map(({ report }) => report.ram_total)));
  const rows = $derived(most / hub.cell > 72 ? 4 : 3);
  const columns = $derived(Math.ceil(most / hub.cell / rows));
</script>

{#snippet identity(machine: State["machines"][number])}
  <a class="who tint-{hub.looks.get(machine.name)?.tint ?? 1}" href={machinePath(machine.name)}>
    <Badge name={machine.name} size="large" />
    <span>
      {machine.name}{rank(machine.name) ? " ★" : ""}
      {#if hub.looks.get(machine.name)?.role}<span class="role">{hub.looks.get(machine.name)?.role}</span>{/if}
      <span class="statusline">
        <StateDot state={stateOf(machine, hub.now)} />{#if machine.report}<Ago at={machine.seen} />{/if}
      </span>
      {#if mode === "list" && machine.report?.vitals?.connection}<span class="role">{machine.report.vitals.connection}</span>{/if}
    </span>
  </a>
{/snippet}

{#snippet toggle(name: string)}
  <button class="reveal" aria-label="Details for {name}" aria-expanded={expanded === name}
    onclick={() => (expanded = expanded === name ? null : name)}>
    {#if mode === "grid"}{expanded === name ? "Hide" : "Details"}{:else}<Icon name="next" />{/if}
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
        <Area values={points} />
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
          {#if key === "jobs" && hasT3}<th class="number">T3</th>{/if}
        {/each}
        <th aria-label="Details"></th>
      </tr>
    </thead>
    <tbody>
      {#each machines as machine (machine.name)}
        {const report = $derived(machine.report)}
        {const own = $derived(stateOf(machine, hub.now))}
        <tr class={{ old: own === "silent" }}>
          <td class="main">
            {@render identity(machine)}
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
            <td class="number" data-label="Jobs">
              <b>{report.jobs.filter(job => job.state === "running").length} running</b>
              <small>{report.jobs.filter(job => job.state === "waiting").length} waiting</small>
            </td>
            {#if hasT3}
              <td class="number" data-label="T3">
                {#if report.vitals?.t3}
                  <b>{report.vitals.t3.running} running</b>
                  <small>{report.vitals.t3.waiting} waiting</small>
                {:else}
                  <small>Unavailable</small>
                {/if}
              </td>
            {/if}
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
            <td class="wide" colspan={keys.length + Number(hasT3) - 1}>
              {#if report}<span class="error">{report.error}</span>{:else}<span class="none">It has not reported yet.</span>{/if}
            </td>
          {/if}
          <td class="action">{@render toggle(machine.name)}</td>
        </tr>
        {#if expanded === machine.name}
          <tr class="expanded"><td class="wide" colspan={keys.length + Number(hasT3) + 1}><MachineDetails {machine} old={own === "silent"} /></td></tr>
        {/if}
      {/each}
    </tbody>
  </table>
  </div>
  {/if}
{/snippet}

<div class="intro">
  <Head title={machines.length ? (comparison ? "Machines" : "Overview") : "No machine is linked yet"}>
    {#if machines.length}
      <span class={{ error: counted.length < machines.length }}>{counted.length} of {machines.length} machines reporting</span>
    {/if}
    <AddMachine />
  </Head>
</div>

{#if machines.length === 0}
  <p class="none">Add a machine to get a setup command for Linux or macOS.</p>
{:else}
  {#if counted.length}<FleetMemory {fleet} now={hub.now} />{/if}
  <div class={["home", { comparison }]}>
    <section class="fleet">
      <div class="view-mode">
        <Choice label="Machine status shortcuts" options={quick} bind:value={status} />
        <div class="options">
          <button class="adjust" aria-expanded={controls} title="Find, filter and sort machines" aria-label="Find, filter and sort machines" onclick={() => controls = !controls}>
            {#if filtered || order}Filters on{/if}<Icon name="search" /><Icon name="filter" />
          </button>
          <Choice label="Machine layout" options={[["list", "List"], ["grid", "Grid"]] as const} bind:value={() => mode, choose} />
        </div>
      </div>
      {#if controls}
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
          <button onclick={() => { query = status = platform = ""; grouping = "group"; order = null; }}>Reset</button>
        </div>
      {/if}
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
          <li>Per machine · One hexagon is {size(hub.cell)}</li>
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
  .attention:has(.urgent) { grid-column: 1 / -1; grid-row: 1; }
  .attention:has(.urgent) .alerts { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr)); column-gap: 2rem; }
  .intro :global(.head) { padding-block: 1.4rem .3rem; }
  .intro :global(.picks) { color: var(--soft); font-size: .9rem; gap: .85rem; }
  .finder, .sensors { display: flex; align-items: center; flex-wrap: wrap; gap: .45rem; color: var(--soft); font-size: .9rem; }
  .finder { margin-bottom: 1rem; }
  .finder input { flex: 1 1 9rem; min-width: 0; color: var(--ink); }
  .finder select { padding-inline: .5rem; }
  .view-mode, .options, .adjust { display: flex; align-items: center; gap: .7rem; }
  .view-mode { flex-wrap: wrap; justify-content: space-between; border-bottom: 1px solid var(--edge); padding-bottom: .6rem; }
  .view-mode > :global(.choice) { background: none; padding: 0; gap: .45rem; flex-wrap: wrap; }
  .view-mode > :global(.choice button) { padding-inline: .4rem; }
  .view-mode > :global(.choice button[aria-pressed=true]) { color: var(--ink); background: transparent; box-shadow: 0 2px var(--honey); border-radius: 0; }
  .view-mode > :global(.choice small) { padding: .08rem .36rem; background: var(--raised); border-radius: .3rem; }
  .view-mode > :global(.choice button[aria-pressed=true] small) { background: var(--glint); }
  .options { margin-left: auto; }
  .adjust { background: transparent; color: var(--soft); }
  .adjust:hover, .adjust[aria-expanded=true] { color: var(--honey-ink); background: var(--raised); }
  .machines .main .who { min-width: 12.5rem; font-size: 1.16rem; }
  .statusline { display: flex; gap: .25rem .65rem; flex-wrap: wrap; align-items: center; margin-top: .16rem; font-weight: 400; color: var(--soft); font-size: .85rem; }
  .action { width: 1%; }
  .action :global(.reveal) { padding: .55rem .35rem; background: none; color: var(--soft); }
  .action :global(.reveal:hover) { background: var(--raised); color: var(--ink); }
  .action :global(.reveal[aria-expanded=true] .icon) { transform: rotate(90deg); }
  .role { display: block; font-size: .87rem; font-weight: 400; color: var(--soft); }
  details { margin-bottom: .8rem; }
  summary { cursor: pointer; background: var(--raised); padding: .6rem .8rem; border-radius: var(--round); overflow-wrap: anywhere; }
  summary span { color: var(--soft); margin-left: .8rem; font-size: .93rem; }
  .sort { background: transparent; padding: .25rem 0; }
  .sort:hover, th[aria-sort] .sort { color: var(--honey-ink); text-decoration: underline; text-underline-offset: .3em; }
  .trend { display: block; width: 7rem; max-width: 100%; height: 1.4rem; overflow: visible; margin: .25rem 0 .25rem auto; }
  .trend > path { stroke: var(--tint); stroke-width: 1.6; stroke-linejoin: round; stroke-linecap: round; fill: none; }
  .old .trend { opacity: .5; }
  .sensors { column-gap: .85rem; }
  .counts { flex-wrap: wrap; }
  .counts .trend { margin-left: 0; }
  .machines :is(th, td):not(:last-child) { padding-right: clamp(.85rem, 2vw, 2.35rem); }
  .machines :is(th, td):nth-last-child(2) { padding-right: .5rem; }
  .machines td { padding-block: .73rem; }
  .machines td.wide :global(.comb) { min-width: 7rem; }
  @media (width < 70rem) {
    .view-mode { border: none; }
    .machines :is(tbody, tr.expanded, tr.expanded td) { display: block; }
  }
  @media (48rem <= width < 70rem) {
    .machines thead { display: none; }
    .machines tr:not(.expanded) { position: relative; display: grid; align-items: start; grid-template-columns: repeat(6, minmax(0, 1fr)); gap: .9rem; border-top: 1px solid var(--edge); padding: 1rem 2rem 1rem 0; }
    .machines td.main { grid-column: span 2; width: auto; }
    .machines td.wide { grid-column: span 4; }
    .machines td.number { width: auto; text-align: left; white-space: normal; }
    .machines td.number::before { content: attr(data-label); color: var(--soft); font-size: .87rem; }
    .machines td:not(:last-child) { border: none; padding: 0; }
    .action { position: absolute; top: 1rem; right: 0; border: none; width: auto; }
    .machines .trend { margin-left: 0; }
  }
  @media (width < 48rem) {
    .machines .main .who { min-width: 0; }
    .intro :global(.picks) { flex-wrap: wrap; }
    .machines thead { display: none; }
    .machines tr:not(.expanded) { position: relative; }
    .action { position: absolute; top: 1.4rem; right: 0; width: auto; }
    .view-mode > :global(.choice) { gap: .1rem; }
    .view-mode > :global(.choice button) { font-size: .85rem; padding-inline: .23rem; }
    .finder input { flex-basis: 100%; }
    .finder select { flex: 1 1 40%; }
    .machines tr:not(.expanded) { grid-template-columns: repeat(3, minmax(0, 1fr)); }
    .machines :is(th, td):not(:last-child) { padding-right: 0; }
    .machines td.main { padding-right: 2.4rem; }
    .trend { margin-left: 0; }
    .machines td { padding-block: 0; }
  }
  @media (width < 24rem) {
    .machines tr:not(.expanded) { grid-template-columns: repeat(2, minmax(0, 1fr)); }
  }
</style>
