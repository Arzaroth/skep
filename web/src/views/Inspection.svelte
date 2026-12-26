<script lang="ts">
  import { onMount } from "svelte";
  import { Asking } from "../lib/asking.svelte.ts";
  import { count, stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { packages, proxyPage, tools, type Inspection } from "../lib/inspect.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";
  import Unread from "../parts/Unread.svelte";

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
  const up = $derived(installed.filter((one) => one.service === "ok").length);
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

<Head title={router ? "Router" : "Versions"}>
  <button disabled={check.isAsking} onclick={refresh}>{check.isAsking ? "Reading…" : "Read again"}</button>
  {#snippet says()}
    {#if machines.length}
      <b>{read.length}</b> of {count(machines.length, "machine")} answered{#if router}. Remuda is installed on <b>{installed.length}</b> and up on <b>{up}</b>. Its proxy is set to run on <b>{enabled.length}</b>{#if enabled.some((one) => one.proxy?.lan)}, and to open to the LAN on <b>{enabled.filter((one) => one.proxy?.lan).length}</b>{/if}.{:else}.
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
    <div class="over"><h2>{router ? "Proxy settings" : "Installed versions"}</h2></div>
    <div class="scroll">
      <table class="rows checks">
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
                <td data-label="Remuda service"><span class="dot {value.service === 'ok' ? 'good' : 'absent'}">{value.service === "ok" ? "up" : (value.service ?? "unknown")}</span></td>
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
                {value.manager}, {value.count} installed
                {#if (value.count ?? 0) > (value.packages?.length ?? 0)}<br />Only the first {value.packages?.length ?? 0} were sent.{/if}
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
