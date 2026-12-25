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

  const signedIn = (label: string) =>
    active
      .filter((login) => login.provider.toLowerCase() === label.toLowerCase())
      .map((login) => `${login.label ?? login.name} on ${login.machine}`)
      .join(", ");
</script>

<Head title="Quotas" />

{#if gauges.length + logins.length === 0}<p class="none">No machine has read TokenGauge or Remuda yet.</p>{/if}
{#each rows as row (row.label)}
  {const used = $derived(signedIn(row.label))}
  {const end = $derived(hub.usage?.now ?? 0)}
  {const lines = $derived(
    row.windows.map(({ label }, index) => ({
      name: label,
      look: `tint-${index + 1}`,
      values: sampled(courseOf(hub.usage?.limits ?? [], row.label, label), end - DAYS * DAY, end, POINTS),
    })),
  )}
  <section class={["quota", { stale: row.stale }]}>
    <div class="over">
      <h2>{row.label} <small>{row.plan_label ?? ""}</small></h2>
      <span class="none">{row.stale ? `Old, ${row.stale_reason ?? "read"}` : "Read"} <Ago at={row.read_at} /></span>
    </div>
    <div class="pair flush">
      <div>
        {#each row.windows as window, index (window.label)}
          {const next = $derived(forecast(window))}
          <div class="window" title={window.tooltip}>
            <span>{window.label}</span>
            <b>{window.value} used</b>
            <Meter
              name={window.label}
              share={window.fraction}
              peak={window.marker}
              isLow={window.fraction >= 1}
              tint="tint-{index + 1}"
              isThick
            />
            <span class={["note", { out: next.isOut }]}>{next.text}</span>
            {#if window.reset}<small>resets in {window.reset}</small>{/if}
          </div>
        {/each}
      </div>
      <div class="about">
        {#each row.notes as note}<p>{note}</p>{/each}
        {#if row.cost?.monthly_usd}
          <p>{dollars(row.cost.today_usd)} today, {dollars(row.cost.monthly_usd)} this month</p>
        {/if}
        {#if used}<p>Signed in: {used}</p>{/if}
      </div>
    </div>
    {#if lines.some(({ values }) => values.some((value) => value !== null))}
      <Chart {lines} start={end - DAYS * DAY} {end} what="{row.label} quotas" />
    {/if}
  </section>
{/each}
{#if rows.length}<p class="none more">The mark on a bar shows where an even pace would be.</p>{/if}
{#if hub.usageLost}<p class="none">The history of the quotas can't be read: {hub.usageLost}</p>{/if}
{#each known[0]?.value.errors ?? [] as { display }}<p class="none">{display}.</p>{/each}
{#each [...problems("TokenGauge", gauges), ...problems("Remuda", logins)] as text}<p class="none">{text}</p>{/each}
