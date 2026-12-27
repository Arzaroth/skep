<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { actions, enabled as canAct, running, updateTargets } from "../lib/actions.svelte.ts";
  import ActionButton from "../parts/ActionButton.svelte";
  import { Asking, type Replies } from "../lib/asking.svelte.ts";
  import { count, stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { hasInventory, proxyPage, tools, updatable, validTime, type Inspection } from "../lib/inspect.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";
  import Packages from "../parts/Packages.svelte";
  import UpdateTools from "../parts/UpdateTools.svelte";
  import Unread from "../parts/Unread.svelte";

  let { machines, view }: { machines: Machine[]; view: "router" | "maintenance" } = $props();
  const router = $derived(view === "router");
  const check = new Asking<Inspection>();
  let addresses = $state<Record<string, string>>({});
  let started = $state(0);
  let before = $state.raw<Replies<Inspection>>({});
  const replies = $derived({ ...(check.isAsking ? before : {}), ...Object.fromEntries(Object.entries(check.replies ?? {}).filter(([, reply]) => reply)) });
  const order = $derived(machines.filter((machine) => stateOf(machine, hub.now) !== "silent").map(({ name }) => name).join("\n"));
  const stocks = $derived(order.split("\n").flatMap((machine) => {
    const found = replies[machine]?.value;
    return found && hasInventory(found) ? [{ machine, found }] : [];
  }));
  const rows = $derived(machines.map((machine) => {
    const name = machine.name;
    const state = stateOf(machine, hub.now);
    const reply = replies[name];
    const value = reply?.value;
    const error = state === "silent" ? "Silent" : state === "new" ? "No report yet" :
      reply?.error ?? (value ? "" : check.isAsking ? "Reading…" : "No reply");
    const updates = updateTargets(name, error ? null : value);
    return { name, value: error ? null : value, updates, error, accounts: machine.report?.tools?.Remuda };
  }));
  const groups = $derived(rows.flatMap(({ updates }) => updates.length ? [updates] : []));
  const read = $derived(rows.flatMap(({ value }) => value ? [value] : []));
  const installed = $derived(read.filter((one) => one.installed));
  const up = $derived(installed.filter((one) => one.service === "ok").length);
  const enabled = $derived(installed.filter((one) => one.proxy?.enabled));
  const versions = $derived(tools.filter((tool) => new Set(read.map((one) => one.tools?.[tool]).filter((v) => v && /^\d/.test(v))).size > 1));

  function refresh() {
    started = hub.now;
    before = replies;
    void check.send({ inspect: view });
  }

  const checked = new WeakSet(actions.tasks.filter((task) => task.finished !== null));
  $effect(() => {
    if (router || check.isAsking || actions.tasks.some((task) => task.target.kind === "update" && task.finished === null)) return;
    const updated = actions.tasks.filter((task) =>
      task.target.kind === "update" && task.finished !== null && task.confirmed && !checked.has(task));
    if (updated.length) {
      for (const task of updated) checked.add(task);
      untrack(refresh);
    }
  });

  onMount(() => {
    refresh();
    return () => check.forget();
  });
</script>

<Head title={router ? "Router" : "Versions"}>
  <button disabled={check.isAsking} onclick={refresh}>{check.isAsking ? "Reading…" : "Read again"}</button>
  {#snippet says()}
    {#if machines.length}
      <b>{read.length}</b> of {count(machines.length, "machine")} {router ? "answered" : "with version data"}{#if router}. Remuda is installed on <b>{installed.length}</b> and up on <b>{up}</b>. Its proxy is set to run on <b>{enabled.length}</b>{#if enabled.some((one) => one.proxy?.lan)}, and to open to the LAN on <b>{enabled.filter((one) => one.proxy?.lan).length}</b>{/if}.{:else}.
        {#if versions.length}<strong class="warn">{versions.join(", ")} {versions.length === 1 ? "differs" : "differ"} between machines.</strong>{:else if read.length > 1}The known versions are the same everywhere.{/if}
      {/if}
      {#if started}<span class="none">Asked <Ago at={started} />.</span>{/if}
    {/if}
  {/snippet}
</Head>
{#if check.problem}<p class="error" role="status">{check.problem}</p>{/if}
{#if !machines.length}
  <Unread isLinked={false} />
{:else}
  <section>
    <div class="over">
      <h2>{router ? "Proxy settings" : "Installed versions"}</h2>
      {#if !router}<UpdateTools {groups} fleet excluded={rows.length - groups.length} disabled={check.isAsking} />{/if}
    </div>
    <div class="scroll">
      <table class="rows checks">
        <thead><tr>
          <th>Machine</th>
          {#each router ? ["Remuda service", "Proxy", "Port", "Access"] : tools as label}
            <th>{label}</th>
          {/each}
          {#if !router}<th class="number">Updates</th>{/if}
        </tr></thead>
        <tbody>
          {#each rows as { name, value, error, updates } (name)}
            <tr>
              <td>
                <Name {name} />
                {#if validTime(value?.reported_at)}<small>Reported <Ago at={value.reported_at} /></small>{/if}
              </td>
              {#if !value || (router && !value.installed)}
                <td colspan={router ? 4 : tools.length + 1} class="wide none">{error || "Remuda is not installed"}</td>
              {:else if router}
                <td data-label="Remuda service"><span class="dot {value.service === 'ok' ? 'good' : 'absent'}">{value.service === "ok" ? "up" : (value.service ?? "unknown")}</span></td>
                <td data-label="Proxy">{value.proxy?.enabled ? "Enabled" : "Off"}</td>
                <td data-label="Port">{value.proxy?.port ?? "Default"}</td>
                <td data-label="Access">{value.proxy?.lan ? "LAN" : "Local only"}</td>
              {:else}
                {#each tools as tool}
                  {const version = $derived(value.tools?.[tool] ?? "Unknown")}
                  <td data-label={tool} class={{ drift: versions.includes(tool) }}>
                    {#if updatable(value).includes(tool) && canAct(name) && /^\d/.test(version)}
                      <span class="upgrade"><ActionButton label={version} description="Update {tool} {version} on {name}"
                        target={{ kind: "update", machine: name, tool, version }} /></span>
                    {:else}{version}{/if}
                  </td>
                {/each}
                <td class="number update">
                  {const task = $derived(running(name))}
                  {#if task?.target.kind === "update"}
                    <span class="working">{task.queued ? "Queued" : (task.index + 1) + " of " + task.steps.length}</span>
                  {:else if updatable(value).length && canAct(name)}
                    <UpdateTools groups={updates.length ? [updates] : []} disabled={check.isAsking} />
                  {:else}<span class="none">Read only</span>{/if}
                </td>
              {/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
  {#if !router && rows.some(({ value, name }) => updatable(value).length && canAct(name))}
    <p class="none about">Select an installed version to update that tool on its machine.</p>
  {/if}
  {#if router && installed.length}
    <section class="block">
      <div class="over"><h2>Logins and proxy pages</h2></div>
      <p class="none">The logins Remuda uses now. To open the proxy, routes and keys of a machine, enter the address of its Remuda page. The address stays in this page.</p>
      {#each rows as { name, value, accounts } (name)}
        {#if value?.installed}
          {const url = $derived(proxyPage(addresses[name] ?? ""))}
          <div class="inspection">
            <Name {name} />
            <div>
              {#each accounts?.value?.credentials.filter((one) => one.active) ?? [] as login}
                <p>{login.provider} <strong>{login.label || login.name}</strong></p>
              {:else}
                <p class="none">{accounts?.error || (accounts?.value ? "No active login" : "No login report")}</p>
              {/each}
            </div>
            <div class="endpoint">
              <input type="url" autocomplete="off" aria-label="Remuda address for {name}" placeholder="https://remuda.example.org" bind:value={addresses[name]} />
              {#if url}
                <a href={url} target="_blank" rel="noopener noreferrer">Open its API proxy</a>
              {:else if addresses[name]}
                <small>Use an HTTPS origin or a local HTTP address without credentials or a path.</small>
              {/if}
            </div>
          </div>
        {/if}
      {/each}
    </section>
  {:else if !router}
    <Packages {stocks} failed={rows.flatMap(({ name, value }) => (value?.error ? [{ name, error: value.error }] : []))} />
  {/if}
{/if}

<style>
  .update { white-space: nowrap; }
  @media (width < 48rem) { .update { grid-column: 1 / -1; text-align: left; } }
  .upgrade :global(button) { display: inline-flex; gap: .55rem; align-items: center; padding: .3rem .5rem; margin-inline: -.5rem; background: transparent; font-variant-numeric: tabular-nums; }
  .upgrade :global(button:enabled:hover) { background: var(--raised); }
  .upgrade :global(svg) { color: var(--honey-ink); }
</style>
