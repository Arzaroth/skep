<script lang="ts">
  import { untrack } from "svelte";

  import { hub } from "../lib/hub.svelte.ts";
  import { TINTS } from "../lib/look.ts";
  import { dollars } from "../lib/money.ts";
  import { problems, readings } from "../lib/tools.ts";
  import type { Machine } from "../lib/types.ts";
  import {
    accounts, change, grouped, month, order, OTHER, slices, together, tokens, total, type By, type Range,
  } from "../lib/usage.ts";
  import Ago from "../parts/Ago.svelte";
  import Bars from "../parts/Bars.svelte";
  import Choice from "../parts/Choice.svelte";
  import Head from "../parts/Head.svelte";
  import Ranks from "../parts/Ranks.svelte";
  import Stat from "../parts/Stat.svelte";

  let { machines }: { machines: Machine[] } = $props();

  const RANGES = { "7d": "7 days", "30d": "30 days", "90d": "90 days", "12m": "12 months" } as const;
  const DAYS: Partial<Record<Range, number>> = { "7d": 7, "30d": 30 };

  let range = $state<Range>("7d");
  let by = $state<By>("model");
  let of = $state<"tokens" | "usd">("tokens");

  $effect(() => {
    void hub.now;
    untrack(() => hub.loadUsage());
  });

  const all = $derived(hub.usage ? accounts(hub.usage) : []);
  const split = $derived<By>(range === "7d" ? by : "account");
  const whole = $derived(slices(all, range, "account"));
  const sum = $derived(total(whole));
  const names = $derived({ account: order(all, "account"), model: order(all, "model"), machine: order(all, "machine") });
  const shown = $derived(
    slices(all, range, split).map((slice) => ({ ...slice, parts: grouped(slice.parts, names[split]) })),
  );
  const today = $derived(total(slices(all, "30d", "account").slice(-1)));
  const busiest = $derived(whole.toSorted((a, b) => total([b])[of] - total([a])[of])[0]);
  const show = $derived(of === "usd" ? dollars : tokens);
  const days = $derived(DAYS[range]);
  const more = $derived(days ? change(all, days, of) : null);
  const recent = (by: By) => (range === "7d" ? together(slices(all, "7d", by)) : month(all, by));
  const read = $derived(
    Object.values(hub.usage?.machines ?? {}).flatMap(({ value, read_at }) => (value && read_at ? [read_at] : [])),
  );

  const tints = $derived.by(() => {
    const known = names.machine.flatMap((name) => hub.looks.get(name)?.tint ?? []);
    const free = Array.from({ length: TINTS }, (_, index) => index + 1).filter((tint) => !known.includes(tint));
    return new Map(names.machine.map((name) => [name, hub.looks.get(name)?.tint ?? free.shift() ?? TINTS]));
  });
  function look(by: By, name: string): string {
    if (name === OTHER || !names[by].includes(name)) return "other";
    return `tint-${by === "machine" ? tints.get(name) : (names[by].indexOf(name) % TINTS) + 1}`;
  }

  const lookIn = (by: By) => (by === split ? (name: string) => look(by, name) : undefined);

  const date = (key: string) =>
    new Date(`${key.length === 7 ? `${key}-01` : key}T00:00:00Z`).toLocaleDateString("en-GB", {
      ...(key.length === 7 ? { month: "long", year: "numeric" } : { weekday: "long", day: "numeric", month: "long" }),
      timeZone: "UTC",
    });
  const compared = (more: number) => `${Math.abs(Math.round(more * 100))}% ${more < 0 ? "less" : "more"}`;
</script>

<Head title="Tokens">
  <Choice label="Range" options={Object.entries(RANGES) as [Range, string][]} bind:value={range} />
  <Choice label="Measure" options={[["tokens", "Tokens"], ["usd", "Cost"]] as const} bind:value={of} />
</Head>

{#if !hub.usage}
  <p class="none">{hub.usageLost ? `Token use can't be read: ${hub.usageLost}` : "Reading token use..."}</p>
{:else if all.length === 0}
  <p class="none">No machine has reported token use yet. It comes from TokenGauge, on machines with skep 0.6.0 or newer.</p>
{:else}
  <div class="strip">
    <Stat label="Tokens" value={tokens(sum.tokens)} note="in the last {RANGES[range]}" />
    <Stat label="Cost" value={dollars(sum.usd)} note="at the price of the API" />
    <Stat label="Today" value={show(today[of])} note="so far, {of === 'usd' ? tokens(today.tokens) : dollars(today.usd)}" />
    {#if busiest}
      <Stat label={range === "12m" ? "Busiest month" : "Busiest day"} value={show(total([busiest])[of])} note={date(busiest.key)} />
    {/if}
    {#if more !== null}
      <Stat label="Compared" value={compared(more)} note="last {days} full days against the {days} before" />
    {/if}
  </div>

  <section class="block">
    <div class="over">
      <h2>{range === "12m" ? "By month" : "By day"}</h2>
      {#if range === "7d"}
        <Choice
          label="Split by"
          options={[["model", "Models"], ["machine", "Machines"], ["account", "Accounts"]] as const}
          bind:value={by}
        />
      {/if}
    </div>
    <Bars slices={shown} names={names[split]} look={(name) => look(split, name)} {of} {show} what="Use by {split}" />
  </section>

  <div class="trio">
    <Ranks title="Models" when={range === "7d" ? "last 7 days" : "this month"} parts={recent("model")} look={lookIn("model")} {of} {show} />
    <Ranks title="Machines" when={range === "7d" ? "last 7 days" : "this month"} parts={recent("machine")} look={lookIn("machine")} isMachines {of} {show} />
    <Ranks title="Accounts" when="last {RANGES[range]}" parts={together(whole)} look={lookIn("account")} {of} {show} />
  </div>
  {#if read.length}<p class="none more">Read by TokenGauge <Ago at={Math.max(...read)} />.</p>{/if}
  {#if hub.usageLost}<p class="none">Newer figures can't be read: {hub.usageLost}</p>{/if}
{/if}
{#each problems("TokenGauge", readings(machines, "TokenGauge").filter(({ error }) => error)) as text}<p class="none">{text}</p>{/each}
