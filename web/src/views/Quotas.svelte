<script lang="ts">
  import { untrack } from "svelte";

  import { hub } from "../lib/hub.svelte.ts";
  import { courseOf, forecast, sampled } from "../lib/limits.ts";
  import { dollars } from "../lib/money.ts";
  import { problems, quotas, readings } from "../lib/tools.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Chart from "../parts/Chart.svelte";
  import Head from "../parts/Head.svelte";
  import Meter from "../parts/Meter.svelte";

  let { machines }: { machines: Machine[] } = $props();

  const DAY = 86400;
  const DAYS = 8;
  const POINTS = 192;

  $effect(() => {
    void hub.now;
    untrack(() => hub.loadUsage());
  });

  const gauges = $derived(readings(machines, "TokenGauge"));
  const logins = $derived(readings(machines, "Remuda"));
  const known = $derived(
    gauges.flatMap(({ value, read_at }) => (value ? [{ value, read_at }] : [])).sort((a, b) => b.read_at - a.read_at),
  );
  const active = $derived(
    logins.flatMap(({ name, value }) =>
      (value?.credentials ?? []).filter((login) => login.active).map((login) => ({ ...login, machine: name })),
    ),
  );
  const rows = $derived(quotas(gauges));
  const measured = $derived(rows.filter(({ windows }) => windows.length));
  const notes = $derived(measured.flatMap(({ label, notes }) => notes.map((note) => `${label}: ${note}.`)));
  const spent = (key: "today_usd" | "monthly_usd") => rows.reduce((sum, { cost }) => sum + (cost?.[key] ?? 0), 0);
  const out = $derived(measured.filter(({ windows }) => windows.some(({ fraction }) => fraction >= 1)).map(({ label }) => label));

  const end = $derived(hub.usage?.now ?? 0);
  const start = $derived(end - DAYS * DAY);
  const courses = $derived(
    measured
      .map(({ label, windows }) => ({
        label,
        lines: windows.map((window, index) => ({
          name: window.label,
          look: `tint-${index + 1}`,
          values: sampled(courseOf(hub.usage?.limits ?? [], label, window.label), start, end, POINTS),
        })),
      }))
      .map((course) => ({ ...course, lines: course.lines.filter(({ values }) => values.some((value) => value !== null)) }))
      .filter(({ lines }) => lines.length > 0),
  );

  function signedIn(label: string): string[] {
    const places = new Map<string, string[]>();
    for (const login of active.filter(({ provider }) => provider.toLowerCase() === label.toLowerCase())) {
      const name = login.label ?? login.name;
      places.set(name, [...(places.get(name) ?? []), login.machine]);
    }
    return [...places].map(([name, machines]) => `${name} on ${machines.join(", ")}`);
  }
</script>

<Head title="Quotas">
  {#snippet says()}
    {#if out.length}<strong class="error">{out.join(" and ")} {out.length === 1 ? "is" : "are"} used up.</strong>{/if}
    {#if spent("monthly_usd")}<b>{dollars(spent("today_usd"))}</b> today, <b>{dollars(spent("monthly_usd"))}</b> this month at API prices.{/if}
  {/snippet}
</Head>

{#if rows.length}
  <table class="rows plans">
    <thead>
      <tr><th>Quota</th><th colspan="2">Used</th><th>Forecast</th><th class="number">Resets in</th></tr>
    </thead>
    {#each rows as row (row.label)}
      {const used = $derived(signedIn(row.label))}
      <tbody class={{ old: row.stale }}>
        <tr class="plan">
          <th colspan="5" scope="rowgroup">
            <h2>{row.label}</h2>
            <small>
              {[row.plan_label, ...used, row.cost?.monthly_usd ? `${dollars(row.cost.monthly_usd)} this month` : ""].filter(Boolean).join(" · ")}
            </small>
            <small class={{ error: row.stale }}>{row.stale ? `Old, ${row.stale_reason ?? "read"}` : "Read"} <Ago at={row.read_at} /></small>
          </th>
        </tr>
        {#each row.windows as window (window.label)}
          {const next = $derived(forecast(window))}
          <tr title={window.tooltip}>
            <td>{window.label}</td>
            <td class="wide most"><Meter name="{row.label} {window.label}" share={window.fraction} mark={window.marker} isLow={window.fraction >= 1} /></td>
            <td class="number" data-label="Used"><b>{window.value}</b></td>
            <td class={["forecast", { low: next.isOut }]}>{next.text}</td>
            <td class="number" data-label="Resets in">{window.reset ?? ""}</td>
          </tr>
        {:else}
          <tr><td colspan="5" class="none">{row.notes.join(", ") || "No figure was reported"}.</td></tr>
        {/each}
      </tbody>
    {/each}
  </table>
  <p class="none about">The mark on a bar is where an even pace would be.</p>
{:else}
  <p class="none">{gauges.length ? "TokenGauge reported no quota windows." : "No machine has reported quotas yet. Quotas come from TokenGauge."}</p>
{/if}

{#if courses.length}
  <section class="block">
    <div class="over"><h2>How full they were</h2></div>
    <div class="charts">
      {#each courses as { label, lines } (label)}
        <div><h3>{label}</h3><Chart {lines} {start} {end} what="{label} quotas" /></div>
      {/each}
    </div>
  </section>
{/if}

<div class="notes">
  {#each notes as note}<p>{note}</p>{/each}
  {#if hub.usageLost}<p>The history of the quotas can't be read: {hub.usageLost}</p>{/if}
  {#each known[0]?.value.errors ?? [] as { display }}<p>{display}.</p>{/each}
  {#each [...problems("TokenGauge", gauges), ...problems("Remuda", logins)] as text}<p>{text}</p>{/each}
</div>
