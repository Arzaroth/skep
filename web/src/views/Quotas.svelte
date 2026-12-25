<script lang="ts">
  import { problems, readings } from "../lib/tools.ts";
  import type { Machine, QuotaRow, QuotaWindow } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Fact from "../parts/Fact.svelte";

  let { machines }: { machines: Machine[] } = $props();

  const gauges = $derived(readings(machines, "TokenGauge"));
  const logins = $derived(readings(machines, "Remuda"));
  const known = $derived(
    gauges.flatMap(({ value, read_at }) => (value ? [{ value, read_at }] : [])).sort((a, b) => b.read_at - a.read_at),
  );
  const rows = $derived.by(() => {
    const newest = new Map<string, QuotaRow & { read_at: number }>();
    for (const { value, read_at } of known) {
      for (const row of value.rows) if (!newest.has(row.label)) newest.set(row.label, { ...row, read_at });
    }
    return [...newest.values()].map((row) => ({ ...row, windows: row.overview.filter(isKnown) })).filter((row) => row.windows.length);
  });
  const active = $derived(
    logins.flatMap(({ name, value }) =>
      (value?.credentials ?? []).filter((login) => login.active).map((login) => ({ ...login, machine: name })),
    ),
  );

  function isKnown(window: QuotaWindow): window is QuotaWindow & { fraction: number } {
    return window.fraction !== null;
  }

  const signedIn = (label: string) =>
    active
      .filter((login) => login.provider.toLowerCase() === label.toLowerCase())
      .map((login) => `${login.label ?? login.name} on ${login.machine}`)
      .join(", ");
  const dollars = (value: number | null) =>
    `US$${(value ?? 0).toLocaleString("en-US", { maximumFractionDigits: (value ?? 0) < 10 ? 2 : 0 })}`;
  const pace = (marker: number | null) =>
    marker === null ? "" : `, an even pace is ${Math.round(marker * 100)}%`;
</script>

<section class="tools">
  <h1>Quotas</h1>
  {#if gauges.length + logins.length === 0}<p class="none">No machine has read TokenGauge or Remuda yet.</p>{/if}
  <div class="quotas">
    {#each rows as row (row.label)}
      {const used = $derived(signedIn(row.label))}
      <article class={{ stale: row.stale }}>
        <h2>{row.label} <small>{row.plan_label ?? ""}</small></h2>
        <dl class="facts">
          {#each row.windows as window (window.label)}
            <Fact
              name={window.label}
              value="{window.value} used"
              share={window.fraction}
              isLow={window.fraction >= 1}
              note={window.reset && `resets in ${window.reset}${pace(window.marker)}`}
              title={window.tooltip}
            />
          {/each}
        </dl>
        {#if row.cost?.monthly_usd}
          <p>{dollars(row.cost.today_usd)} today, {dollars(row.cost.monthly_usd)} this month</p>
        {/if}
        {#if used}<p>Signed in: {used}</p>{/if}
        <p class="none">{row.stale ? `Old, ${row.stale_reason ?? "read"}` : "Read"} <Ago at={row.read_at} /></p>
      </article>
    {/each}
  </div>
  {#each known[0]?.value.errors ?? [] as { display }}<p class="none">{display}.</p>{/each}
  {#each [...problems("TokenGauge", gauges), ...problems("Remuda", logins)] as text}<p class="none">{text}</p>{/each}
</section>
