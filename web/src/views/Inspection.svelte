<script lang="ts">
  import { onMount } from "svelte";
  import { Asking } from "../lib/asking.svelte.ts";
  import { stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { hasInventory, packages, proxyPage, tools, type Inspection } from "../lib/inspect.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";
  import Stat from "../parts/Stat.svelte";

  let { machines, view }: { machines: Machine[]; view: "router" | "maintenance" } = $props();
  const router = $derived(view === "router");
  const check = new Asking<Inspection>();
  let filter = $state("");
  let addresses = $state<Record<string, string>>({});
  let started = $state(0);
  const rows = $derived(machines.map((machine) => {
    const name = machine.name;
    const state = stateOf(machine, hub.now);
    const reply = check.replies?.[name];
    const value = reply?.value;
    const error = state === "silent" ? "Silent" : state === "new" ? "No report yet" :
      reply?.error ?? (value ? "" : check.isAsking ? "Reading…" : "No reply");
    return { name, value: error ? null : value, error, accounts: machine.report?.tools?.Remuda };
  }));
  const read = $derived(rows.flatMap(({ value }) => value ? [value] : []));
  const installed = $derived(read.filter((one) => one.installed));
  const enabled = $derived(installed.filter((one) => one.proxy?.enabled));
  const versions = $derived(tools.filter((tool) => new Set(read.map((one) => one.tools?.[tool]).filter((v) => v && /^\d/.test(v))).size > 1));

  function refresh() {
    started = hub.now;
    void check.send({ inspect: view });
  }

  onMount(() => {
    refresh();
    return () => check.forget();
  });
</script>

<Head title={router ? "Router" : "Maintenance"}>
  <button disabled={check.isAsking} onclick={refresh}>{check.isAsking ? "Reading…" : "Read again"}</button>
  {#if started}<span class="none">Requested <Ago at={started} /></span>{/if}
</Head>
{#if check.problem}<p class="error" role="status">{check.problem}</p>{/if}
{#if !machines.length}
  <p class="none">No machine is linked yet.</p>
{:else}
  <div class="strip">
    <Stat label="Replies" value={String(read.length)} of="/ {machines.length}" note="machines read" />
    {#if router}
      <Stat label="Remuda" value={String(installed.length)} note="installed" />
      <Stat label="Proxy enabled" value={String(enabled.length)} note="in settings" />
      <Stat label="LAN access" value={String(enabled.filter((one) => one.proxy?.lan).length)} note="configured" />
    {:else}
      <Stat label="Tools" value={String(tools.length)} note="checked per machine" />
      <Stat label="Version differences" value={String(versions.length)} note={versions.join(", ") || "among known versions"} />
      <Stat label="Inventories" value={String(read.filter(hasInventory).length)} note="package lists read" />
    {/if}
  </div>
  <section class="block">
    <div class="over"><h2>{router ? "Proxy settings" : "Installed versions"}</h2></div>
    <div class="scroll">
      <table class="cards">
        <thead><tr>
          <th>Machine</th>
          {#each router ? ["Remuda service", "Proxy", "Port", "Access"] : tools as label}
            <th>{label}</th>
          {/each}
        </tr></thead>
        <tbody>
          {#each rows as { name, value, error } (name)}
            <tr>
              <td><Name {name} /></td>
              {#if !value || (router && !value.installed)}
                <td colspan="4" class="wide none">{error || "Remuda is not installed"}</td>
              {:else if router}
                <td data-label="Remuda service"><span class="dot {value.service === 'ok' ? 'good' : 'absent'}">{value.service ?? "Unknown"}</span></td>
                <td data-label="Proxy">{value.proxy?.enabled ? "Enabled" : "Off"}</td>
                <td data-label="Port">{value.proxy?.port ?? "Default"}</td>
                <td data-label="Access">{value.proxy?.lan ? "LAN" : "Local only"}</td>
              {:else}
                {#each tools as tool}
                  <td data-label={tool} class={{ drift: versions.includes(tool) }}>{value.tools?.[tool] ?? "Unknown"}</td>
                {/each}
              {/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
  {#if router && installed.length}
    <section class="block">
      <h2>Active logins</h2>
      <p class="none">Service checks come from Remuda doctor. Open the machine’s Remuda page to manage its proxy, routes and keys.</p>
      {#each rows as { name, value, accounts } (name)}
        {#if value?.installed}
          {const url = $derived(proxyPage(addresses[name] ?? ""))}
          <div class="inspection">
            <Name {name} />
            <div>
              {#each accounts?.value?.credentials.filter((one) => one.active) ?? [] as login}
                <p>{login.provider} · <strong>{login.label || login.name}</strong></p>
              {:else}
                <p class="none">{accounts?.error || (accounts?.value ? "No active login" : "No login report")}</p>
              {/each}
            </div>
            <div class="endpoint">
              <input type="url" autocomplete="off" aria-label="Remuda address for {name}" placeholder="https://remuda.example.org" bind:value={addresses[name]} />
              {#if url}
                <a href={url} target="_blank" rel="noopener noreferrer">Open API proxy ↗</a>
              {:else if addresses[name]}
                <small>Use an HTTPS origin or a local HTTP address without credentials or a path.</small>
              {/if}
            </div>
          </div>
        {/if}
      {/each}
    </section>
  {:else if !router}
    <section class="block">
      <div class="over"><h2>System packages</h2><input type="search" aria-label="Filter packages" placeholder="Package or version" bind:value={filter} /></div>
      {#each rows as { name, value } (name)}
        {#if value}
          {const matches = $derived(packages(value, filter))}
          <div class="inspection">
            <Name {name} />
            {#if value.error}
              <span class="error">{value.error}</span>
            {:else}
              <span class="none">
                {value.manager} · {value.count} installed
                {#if (value.count ?? 0) > (value.packages?.length ?? 0)}<br />Only the first 5,000 packages were sent.{/if}
              </span>
              <details open={!!filter.trim()}>
                <summary>{matches.length} {filter.trim() ? "matches" : "packages"}</summary>
                <ul>{#each matches.slice(0, 100) as line}<li>{line}</li>{/each}</ul>
                {#if matches.length > 100}<p class="none">Showing the first 100. Filter to narrow the list.</p>{/if}
              </details>
            {/if}
          </div>
        {/if}
      {/each}
    </section>
  {/if}
{/if}
