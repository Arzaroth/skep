<script lang="ts">
  import { untrack } from "svelte";
  import { byDay, lines, past, type Event, type Kind } from "../lib/activity.svelte.ts";
  import { short } from "../lib/comb.ts";
  import { count } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";
  import Choice from "../parts/Choice.svelte";
  import Head from "../parts/Head.svelte";
  import Icon, { type IconName } from "../parts/Icon.svelte";
  import Name from "../parts/Name.svelte";

  const DAYS = [[1, "Last day"], [7, "7 days"], [30, "30 days"]] as const;
  const ICONS: Record<Kind, IconName> = { job: "jobs", killed: "jobs", missed: "alert", alert: "alert", setup: "agents", skep: "skep" };
  const GROUPS = { jobs: "Jobs", killed: "Killed", alert: "Alerts", setup: "Agents", skep: "skep" } as const;
  type Group = keyof typeof GROUPS;
  const WHEN: Record<number, string> = { 1: "day", 7: "7 days", 30: "30 days" };
  const STEP = 60;

  let { machines }: { machines: Machine[] } = $props();

  let view = $state<"events" | "logs">("events");
  let wanted = $state<"" | Group>("");
  let machine = $state("");
  let shown = $state(STEP);

  const only = $derived(machines.some(({ name }) => name === machine) ? machine : "");
  const isIn = (event: Event, group: Group) => event.kind === group || (group === "jobs" && ["job", "killed", "missed"].includes(event.kind));
  const here = $derived((past.activity?.events ?? []).filter((event) => !only || event.machine === only));
  const groups = $derived(
    (Object.keys(GROUPS) as Group[])
      .map((group) => [group, GROUPS[group], here.filter((event) => isIn(event, group)).length] as const)
      .filter(([, , count]) => count),
  );
  const killed = $derived(here.filter(({ kind }) => kind === "killed").length);
  const alerts = $derived(here.filter(({ kind }) => kind === "alert").length);
  const group = $derived(groups.some(([group]) => group === wanted) ? wanted : "");
  const events = $derived(here.filter((event) => !group || isIn(event, group)));
  const entries = $derived(lines(past.log.replies ?? {}).filter((entry) => !only || entry.machine === only));
  const bad = $derived(entries.filter((entry) => entry.is_bad).length);
  const total = $derived(view === "events" ? events.length : entries.length);
  const failed = $derived(
    Object.entries(past.log.replies ?? {}).flatMap(([name, reply]) =>
      [reply?.error, ...(reply?.value?.notes ?? [])].flatMap((text) => (text && (!only || name === only) ? [`${name}: ${text}`] : [])),
    ),
  );
  const minute = $derived(Math.floor(hub.now / 60));

  $effect(() => {
    void [minute, past.days];
    if (view === "events") untrack(() => past.load(hub.now));
  });

  const clock = (at: number) => new Date(at * 1000).toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  function look(next: "events" | "logs") {
    view = next;
    shown = STEP;
    if (next === "logs" && !past.log.replies && !past.log.isAsking) past.readLogs();
  }
</script>

<Head title="Activity">
  <Choice label="What to show" options={[["events", "Events"], ["logs", "Logs"]] as const} bind:value={() => view, look} />
  {#if view === "events"}
    <Choice label="When" options={DAYS} bind:value={past.days} />
  {:else}
    <button disabled={past.log.isAsking} onclick={() => past.readLogs()}>{past.log.isAsking ? "Reading" : "Read again"}</button>
  {/if}
  {#snippet says()}
    {#if view === "logs"}
      {#if entries.length}<b>{count(entries.length, "line")}</b>{#if bad}, <strong class="error">{count(bad, "error")}</strong>{/if}.{/if}
    {:else if past.activity}
      {past.activity.left_out ? "The newest " : ""}<b>{count(here.length, "event")}</b> of the last {WHEN[past.days]}{#if killed}, <strong class="error">{count(killed, "job")} killed</strong>{/if}{#if alerts}, <b>{count(alerts, "alert")}</b>{/if}.
    {/if}
  {/snippet}
</Head>

<div class="picks filters">
  {#if view === "events" && groups.length > 1}
    <Choice label="Kind" options={[["", "All", here.length] as const, ...groups]} bind:value={() => group, (group) => (wanted = group)} />
  {/if}
  {#if machines.length > 1}
    <Choice
      label="Machine"
      options={[["", "All machines"], ...machines.map(({ name }) => [name, name] as const)]}
      bind:value={() => only, (only) => (machine = only)}
    />
  {/if}
</div>

{#if view === "events"}
  {#if past.lost}<p class="error" role="status">{past.lost}</p>{/if}
  {#if past.activity}
    {#each byDay(events.slice(0, shown), hub.now) as [day, rows] (day)}
      <section class="day">
        <h2>{day}</h2>
        <ul class="events">
          {#each rows as event}
            <li class={event.kind}>
              <time datetime={new Date(event.at * 1000).toISOString()}>{clock(event.at)}</time>
              <Icon name={ICONS[event.kind] ?? "activity"} />
              <p>
                <strong>{event.title}</strong>
                <span>{event.project ? `${short(event.project)}, ` : ""}{event.detail}</span>
              </p>
              {#if event.machine}<Name name={event.machine} />{/if}
            </li>
          {/each}
        </ul>
      </section>
    {:else}
      <p class="none">No events match these filters.</p>
    {/each}
    {#if past.activity.left_out && total <= shown}<p class="none">{past.activity.left_out} older ones are left out.</p>{/if}
  {:else if !past.lost}
    <p class="none" role="status">Reading events…</p>
  {/if}
{:else}
  {#if past.log.problem}<p class="error" role="status">{past.log.problem}</p>{/if}
  {#each failed as text}<p class="error">{text}</p>{/each}
  {#if past.log.isAsking}
    <p class="none" role="status">Asking {past.log.waiting.join(", ") || "the machines"}.</p>
  {/if}
  {#each byDay(entries.slice(0, shown), hub.now) as [day, rows] (day)}
    <section class="day">
      <h2>{day}</h2>
      <ul class="events">
        {#each rows as entry}
          <li class={{ killed: entry.is_bad }}>
            <time datetime={new Date(entry.at * 1000).toISOString()}>{clock(entry.at)}</time>
            <Icon name={entry.is_bad ? "alert" : "activity"} />
            <p><strong>{entry.text}</strong><span>{entry.from}</span></p>
            <Name name={entry.machine} />
          </li>
        {/each}
      </ul>
    </section>
  {:else}
    {#if !past.log.isAsking && !past.log.problem && !failed.length}
      <p class="none" role="status">The logs are empty.</p>
    {/if}
  {/each}
{/if}
{#if total > shown}
  <button class="more" onclick={() => (shown += STEP * 2)}>Show {Math.min(STEP * 2, total - shown)} more</button>
{/if}
