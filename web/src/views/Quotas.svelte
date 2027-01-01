<script lang="ts">
  import Provider from "../parts/Provider.svelte";
  import { untrack } from "svelte";

  import { hub } from "../lib/hub.svelte.ts";
  import { historyOf, outlook, type View } from "../lib/limits.ts";
  import { dollars } from "../lib/money.ts";
  import { problems, quotas, readings } from "../lib/tools.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import QuotaGraph from "../parts/QuotaGraph.svelte";
  import Choice from "../parts/Choice.svelte";
  import Head from "../parts/Head.svelte";
  import Meter from "../parts/Meter.svelte";

  let { machines }: { machines: Machine[] } = $props();

  let hours = $state(24);
  let view = $state<View>("left");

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
  const rows = $derived(quotas(gauges, hub.now));
  const measured = $derived(rows.filter(({ windows }) => windows.length));
  const notes = $derived(measured.flatMap(({ label, notes }) => notes.map((note) => ({ label, note }))));
  const spent = (key: "today_usd" | "monthly_usd") => rows.reduce((sum, { cost }) => sum + (cost?.[key] ?? 0), 0);
  const out = $derived(measured.filter(({ windows, stale }) => !stale && windows.some(({ fraction }) => fraction >= 1)).map(({ label }) => label));

  const end = $derived(hub.usage?.now ?? 0);
  const colors = ["light-dark(#126197, #68b7fe)", "light-dark(#a54c07, #f0a150)", "light-dark(#006a4b, #51c79a)",
    "light-dark(#7041ac, #c79bfa)", "light-dark(#ab2951, #fb819c)"];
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
  <Choice label="History" options={[[6, "6h"], [24, "24h"], [72, "3d"], [192, "8d"]] as const} bind:value={hours} />
  <Choice label="Quota view" options={[["left", "Remaining"], ["used", "Used"], ["drain", "Drain"]] as const} bind:value={view} />
  {#snippet says()}
    {#if out.length}<strong class="error">{#each out as name, index}{index ? " and " : ""}<Provider {name} />{name}{/each} {out.length === 1 ? "is" : "are"} used up.</strong>{/if}
    {#if spent("monthly_usd")}<b>{dollars(spent("today_usd"))}</b> today, <b>{dollars(spent("monthly_usd"))}</b> this month at API prices.{/if}
  {/snippet}
</Head>

{#if rows.length}
  {#each rows as row, i (row.label)}
    {const used = $derived(signedIn(row.label))}
    <section class="account" style:--tint={colors[i % colors.length]}>
      <header>
        <h2><Provider name={row.label} />{row.label}</h2>
        <span>{[row.plan_label, ...used, row.cost?.monthly_usd ? dollars(row.cost.monthly_usd) + " this month" : ""].filter(Boolean).join(" · ")}</span>
        <small class={{ error: row.stale }}>{row.stale ? "Old, " + (row.stale_reason ?? "read") : "Read"} <Ago at={row.read_at} /></small>
      </header>
      {#each row.windows as window (window.label)}
        {const next = $derived(outlook(window, hub.now - row.read_at, row.stale))}
        {const name = $derived(row.label + " " + window.label)}
        <div class="limit">
          <div class="amount" title={window.tooltip}>
            <strong>{window.label}</strong>
            <div><b>{view === "left" ? Math.round((1 - window.fraction) * 100) + "%" : window.value}</b> {view === "left" ? "left" : "used"}</div>
            <Meter name={name + (view === "left" ? " remaining" : " used")}
              share={view === "left" ? 1 - window.fraction : window.fraction}
              mark={view === "left" && window.marker != null ? 1 - window.marker : window.marker} isLow={window.fraction >= 1} />
            <small>{view === "left" ? window.value + " used" : Math.round((1 - window.fraction) * 100) + "% left"}</small>
          </div>
          <div class="graph">
            <QuotaGraph points={historyOf(hub.usage, row, window.label)} {end} {hours} {view} {window} stale={!next?.projected || !!hub.usageLost} readAt={row.read_at} {name} />
          </div>
          <div class="reset">
            <small>{!next ? "Old reading" : next.reset ? "Resets in" : "No reset time"}</small>
            {#if next}
              <strong>{next.reset ?? ""}</strong>
              <span class={next.isOut ? "error" : "none"}>{next.text}</span>
            {/if}
          </div>
        </div>
      {:else}
        <p class="none">{row.notes.join(", ") || "No figure was reported"}.</p>
      {/each}
    </section>
  {/each}
  <p class="none about">{view === "drain" ? "Drain shows the hourly rate between readings. Resets and missing readings leave gaps." : "Dashed lines project TokenGauge’s forecast. The mark on each bar shows an even pace."}</p>
{:else}
  <p class="none">{known.length ? "TokenGauge reported no quota windows." : "No machine has reported quotas yet. Quotas come from TokenGauge."}</p>
{/if}

<div class="notes">
  {#each notes as { label, note }}<p><Provider name={label} />{label} · {note}</p>{/each}
  {#if hub.usageLost}<p>The history of the quotas can't be read: {hub.usageLost}</p>{/if}
  {#each known[0]?.value.errors ?? [] as { display }}<p>{display}.</p>{/each}
  {#each [...problems("TokenGauge", gauges), ...problems("Remuda", logins)] as text}<p>{text}</p>{/each}
</div>

<style>
  .account { border: 1px solid var(--edge); border-radius: .85rem; background: var(--panel); padding: 1.15rem clamp(.9rem, 2vw, 1.65rem) .6rem; margin-bottom: 1.25rem; }
  .account header { display: flex; flex-wrap: wrap; align-items: baseline; gap: .3rem .85rem; color: var(--soft); }
  h2 { font-size: 1.28rem; color: var(--ink); }
  .account header { border-bottom: 1px solid var(--edge); padding-bottom: .85rem; }
  .limit + .limit { border-top: 1px solid var(--edge); }
  header small { margin-left: auto; }
  .limit { display: grid; grid-template-columns: minmax(9rem, 1fr) minmax(0, 4fr) minmax(10rem, 1fr); align-items: center; gap: clamp(1rem, 4vw, 4rem); padding-block: .8rem; }
  .amount, .reset { color: var(--soft); font-size: .95rem; }
  .amount strong { font-weight: 500; color: var(--ink); }
  .amount b { font-size: 2.1rem; letter-spacing: -.035em; color: var(--ink); }
  .amount :global(.meter) { margin-block: .35rem; }
  .reset strong { display: block; color: var(--ink); font-size: 1.38rem; margin-block: .15rem; }
  .reset span { display: block; }
  @media (width < 48rem) {
    .limit { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .3rem 1rem; overflow-wrap: anywhere; }
    .graph { grid-row: 2; grid-column: 1/-1; }
    .reset { text-align: right; }
    header small { margin-left: 0; }
  }
</style>
