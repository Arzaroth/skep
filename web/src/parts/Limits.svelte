<script lang="ts">
  import Provider from "../parts/Provider.svelte";
  import { hub } from "../lib/hub.svelte.ts";
  import { percent } from "../lib/fleet.ts";
  import { forecast } from "../lib/limits.ts";
  import { dollars } from "../lib/money.ts";
  import { quotas, readings } from "../lib/tools.ts";
  import type { Machine } from "../lib/types.ts";
  import Meter from "./Meter.svelte";

  let { machines }: { machines: Machine[] } = $props();

  const rows = $derived(quotas(readings(machines, "TokenGauge"), hub.now));
  const fullest = $derived(
    rows
      .flatMap(({ label, stale, windows }) => {
        const window = windows.toSorted((a, b) => b.fraction - a.fraction)[0];
        return window && window.fraction > 0 ? [{ name: label, stale, window }] : [];
      })
      .toSorted((a, b) => b.window.fraction - a.window.fraction),
  );
  const spent = (key: "today_usd" | "monthly_usd") => rows.reduce((sum, { cost }) => sum + (cost?.[key] ?? 0), 0);
</script>

{#if rows.length}
  <section>
    <div class="over"><h2><a href="/quotas">Quotas</a></h2></div>
    <ul class="limits">
      {#each fullest as { name, stale, window } (name)}
        <li class={{ old: stale, out: !stale && window.fraction >= 1 }}>
          <span><Provider {name} />{name} <small>{window.label}{stale ? ", old" : ""}</small></span>
          <b>{percent(window.fraction)}</b>
          <Meter name="{name} {window.label}" share={window.fraction} mark={window.marker} isLow={!stale && window.fraction >= 1} />
          {#if !stale && forecast(window).isOut && window.fraction < 1}<small class="low">{forecast(window).text}</small>{/if}
        </li>
      {:else}
        <li class="none">{rows.some(({ windows }) => windows.length) ? "Nothing is used yet." : "No figure was reported."}</li>
      {/each}
    </ul>
    {#if spent("monthly_usd")}
      <p class="none"><a href="/tokens">{dollars(spent("today_usd"))} today, {dollars(spent("monthly_usd"))} this month</a> at API prices</p>
    {/if}
  </section>
{/if}
