<script lang="ts">
  import Provider from "../parts/Provider.svelte";
  import { onMount, untrack } from "svelte";
  import { actions, dotfiles, dotfilesTargets, enabled as canAct, inspectedUpdates, running, updateTargets } from "../lib/actions.svelte.ts";
  import Details from "../parts/Details.svelte";
  import { Asking, type Replies } from "../lib/asking.svelte.ts";
  import { count, stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { meshReport, canFastForward, hasInventory, position, proxyPage, tools, preview, serviceDetails, validTime, type Inspection } from "../lib/inspect.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";
  import Packages from "../parts/Packages.svelte";
  import UpdateTools from "../parts/UpdateTools.svelte";
  import Unread from "../parts/Unread.svelte";

  let { machines, view }: { machines: Machine[]; view: "router" | "maintenance" | "dotfiles" } = $props();
  const files = $derived(view === "dotfiles");
  const router = $derived(view === "router");
  const check = new Asking<Inspection>();
  let addresses = $state<Record<string, string>>({});
  let editing = $state("");
  let draft = $state("");
  let storageError = $state<Record<string, boolean>>({});
  function address(name: string) {
    if (Object.hasOwn(addresses, name)) return addresses[name] ?? "";
    try { return localStorage.getItem("skep:remuda:" + name) ?? ""; } catch { return ""; }
  }
  function remember(name: string) {
    const origin = draft ? new URL(draft).origin : "";
    addresses = { ...addresses, [name]: origin };
    editing = "";
    storageError[name] = false;
    try {
      if (origin) localStorage.setItem("skep:remuda:" + name, origin);
      else localStorage.removeItem("skep:remuda:" + name);
    } catch { storageError[name] = true; }
  }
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
    const updates = files ? dotfilesTargets(name, error ? null : value?.checkout) : updateTargets(name, error ? null : value);
    return { name, value: error ? null : value, updates, error, accounts: machine.report?.tools?.Remuda };
  }));
  const groups = $derived(rows.flatMap(({ updates }) => updates.length ? [updates] : []));
  const upgrades = $derived(rows.reduce((sum, { value }) => sum + tools.filter((tool) => {
    const release = preview(value, tool, hub.now);
    return release.available && !release.label;
  }).length, 0));
  const read = $derived(rows.flatMap(({ value }) => value && (!files || value.checkout) ? [value] : []));
  const commits = $derived(new Set(read.flatMap((one) => one.checkout ? [one.checkout.head] : [])));
  const installed = $derived(read.filter((one) => one.installed));
  const up = $derived(installed.filter((one) => one.service === "ok").length);
  const enabled = $derived(installed.filter((one) => one.proxy?.enabled));
  const versions = $derived(tools.filter((tool) => new Set(read.map((one) => one.tools?.[tool]).filter((v) => v && /^\d/.test(v))).size > 1));

  let revision = $state(0);
  let requested = $state(0);
  async function refresh(force = true) {
    started = hub.now;
    before = replies;
    revision = dotfiles.revision;
    const done = router || files ? [] : [...actions.updates];
    requested = done.length;
    await check.send({ inspect: view, refresh: force && view === "maintenance" });
    if (done.length && check.replies && !check.problem) {
      requested = inspectedUpdates(done, check.replies);
    }
  }

  $effect(() => {
    if (router || check.isAsking) return;
    if (files ? dotfiles.revision === revision : actions.updates.length <= requested) return;
    if (!actions.tasks.some((task) => task.target.kind === "update" && task.finished === null)) untrack(refresh);
  });

  onMount(() => {
    refresh(false);
    return () => check.forget();
  });
</script>

<Head title={router ? "Router" : files ? "Dotfiles" : "Versions"}>
  <button disabled={check.isAsking} onclick={() => refresh()}>{check.isAsking ? "Reading…" : "Read again"}</button>
  {#snippet says()}
    {#if files && machines.length}
      <b>{read.length}</b> of {count(machines.length, "machine")} with a checkout.
      <strong class={{ warn: read.some((one) => one.checkout?.dirty) }}>{read.filter((one) => one.checkout?.dirty).length} dirty.</strong>
      {#if commits.size > 1}<strong class="warn">{commits.size} different commits.</strong>{/if}
      Upstream counts use the last fetch.
      {#if started}<span class="none">Asked <Ago at={started} />.</span>{/if}
    {:else if machines.length}
      <b>{read.length}</b> of {count(machines.length, "machine")} {router ? "answered" : "with version data"}{#if router}. Remuda is installed on <b>{installed.length}</b> and up on <b>{up}</b>. Its proxy is set to run on <b>{enabled.length}</b>{#if enabled.some((one) => one.proxy?.lan)}, and to open to the LAN on <b>{enabled.filter((one) => one.proxy?.lan).length}</b>{/if}.{:else}.
        <b>{count(upgrades, "confirmed upgrade")}.</b>
        {#if versions.length}<strong class="warn">{versions.join(", ")} {versions.length === 1 ? "differs" : "differ"} between machines.</strong>{:else if read.length > 1}No differences among known installed versions.{/if}
      {/if}
      {#if started}<span class="none">Asked <Ago at={started} />.</span>{/if}
    {/if}
  {/snippet}
</Head>
{#if router}
  <p class="about">See which logins are active and where each machine can send AI requests. A tool talks to its local Remuda proxy. A mesh can forward the request to a paired machine, using that machine’s login. Change routes and permissions in Remuda.</p>
{/if}
{#if check.problem}<p class="error" role="status">{check.problem}</p>{/if}
{#if !machines.length}
  <Unread isLinked={false} />
{:else}
  <section>
    <div class="over">
      <h2>{router ? "Proxy settings" : files ? "~/dotfiles" : "Installed → available"}</h2>
      {#if !router && (files || groups.length)}<UpdateTools {groups} fleet excluded={rows.length - groups.length} disabled={check.isAsking} />{/if}
    </div>
    <div class="scroll">
      <table class="rows checks">
        <thead><tr>
          <th>Machine</th>
          {#each router ? ["Remuda service", "Proxy", "Port", "Access"] : files ? ["Branch", "Commit", "Working tree", "Upstream", "Position"] : tools as label}
            <th>{label}{#if !router && !files && versions.includes(label)}<small>Varies</small>{/if}</th>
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
              {#if !value || (router && !value.installed) || (files && !value.checkout)}
                <td colspan={router ? 4 : files ? 6 : tools.length + 1} class="wide none">{error || (files ? "No checkout reported" : "Remuda is not installed")}</td>
              {:else if router}
                <td data-label="Remuda service">
                  {#if value.service === "ok"}<span class="dot good">up</span>
                  {:else}
                    {const info = $derived(serviceDetails(value))}
                    <Details label={info.level} tone="dot {info.level}" description="Remuda service on {name} · {info.level}">
                      <b>{info.cause}</b>
                      {#if info.remedy}<span>{info.remedy}</span>{/if}
                    </Details>
                  {/if}
                </td>
                <td data-label="Proxy">{value.proxy?.enabled ? "Enabled" : "Off"}</td>
                <td data-label="Port">{value.proxy?.port ?? "Default"}</td>
                <td data-label="Access">{value.proxy?.lan ? "LAN" : "Local only"}</td>
              {:else}
                {#if files && value.checkout}
                  {const repo = $derived(value.checkout)}
                  <td data-label="Branch">{repo.branch}</td>
                  <td data-label="Commit"><code title={repo.head}>{repo.head.slice(0, 10)}</code></td>
                  <td data-label="Working tree"><span class="dot {repo.dirty ? 'warn' : 'good'}">{repo.dirty ? "Dirty" : "Clean"}</span></td>
                  <td data-label="Upstream">{repo.upstream || "None"}</td>
                  <td data-label="Position" class={{ warn: repo.ahead && repo.behind }}>{position(repo)}</td>
                {:else}
                  {#each tools as tool}
                    {const version = $derived(value.tools?.[tool] ?? "Unknown")}
                    {const next = $derived(preview(value, tool, hub.now))}
                    {const target = $derived(updates.find((item) => item.tool === tool))}
                    <td data-label={tool}>
                      {#if next.available}
                        <Details label={version + " → " + next.available} description="{tool} {version} → {next.available} release details on {name}">
                          <b>{tool} {version} → {next.available}</b>
                          <a href={next.url} target="_blank" rel="noopener noreferrer">Release notes for {next.available} ↗</a>
                          {#if value.releases?.[tool]}<span>Checked <Ago at={value.releases[tool].checked_at} /></span>{/if}
                        </Details>
                      {:else}{version}{/if}
                      {#if next.label}<small>{next.label}</small>{/if}
                      {#if target}<UpdateTools groups={[[target]]} single disabled={check.isAsking} />{/if}
                    </td>
                  {/each}
                {/if}
                <td class="number update">
                  {const task = $derived(running(name))}
                  {#if files && task}
                    <span class="working">{task.queued ? "Queued" : task.verb}</span>
                  {:else if files && canAct(name) && !updates.length}
                    <span class="none">{value.checkout && canFastForward(value.checkout) ? "Confirmed" : "Skipped"}</span>
                  {:else if task?.target.kind === "update"}
                    <span class="working">{task.queued ? "Queued" : (task.index + 1) + " of " + task.steps.length}</span>
                  {:else if updates.length && canAct(name)}
                    <UpdateTools groups={updates.length ? [updates] : []} disabled={check.isAsking} />
                  {:else}<span class="none">{canAct(name) && !validTime(value.reported_at) ? "None confirmed" : "Read only"}</span>{/if}
                </td>
              {/if}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
  {#if !router && !files}
    <p class="none about">Select a version change for release notes. Read again checks for releases now. Older agents and report-only machines show installed versions only.</p>
  {/if}
  {#if router && installed.length}
    <section class="block">
      <div class="over"><h2>Active logins and mesh routes</h2></div>
      <p class="none">Routes are listed in priority order. A console address is optional. It saves a shortcut in this browser only. Adding one does not pair machines or change routing.</p>
      {#each rows as { name, value, accounts } (name)}
        {#if value?.installed}
          {const url = $derived(proxyPage(address(name)))}
          {const mesh = $derived(meshReport(value.mesh))}
          <div class="inspection">
            <Name {name} />
            <div>
              {#each accounts?.value?.credentials.filter((one) => one.active) ?? [] as login}
                <p><Provider name={login.provider} />{login.provider} <strong>{login.label || login.name}</strong></p>
              {:else}
                <p class="none">{accounts?.error || (accounts?.value ? "No active login" : "No login report")}</p>
              {/each}
            </div>
            <div class="endpoint">
              {#if mesh}
                <p><b>{mesh.order.map((peer) => peer === "local" ? "This machine" : peer).join(" → ")}</b>
                  {#if !value.proxy?.enabled} · Proxy off{:else if !mesh.order.includes("local")} · Remote only{/if}</p>
                <small>Try the next route on {Object.entries(mesh.fallback).filter(([, on]) => on).map(([key]) => key === "connection" ? "connection failure" : key === "quota" ? "quota refusal" : "unavailability").join(", ") || "no failures"} · {count(mesh.grants, "incoming grant")}</small>
                {#each mesh.peers as peer}
                  <p>{peer.name} · {peer.capabilities ? "Reachable" : peer.ms == null ? "No recent reading" : "Unreachable"}
                    {#if peer.capabilities}
                      {#each peer.capabilities.providers as provider}<span><Provider name={provider} />{provider} </span>{/each}
                      <small>{peer.capabilities.formats.join(", ")}{peer.capabilities.streaming ? " · Streaming" : ""}</small>
                    {/if}
                  </p>
                {/each}
              {:else}
                <small>No mesh report. Check that Remuda 0.60 or later is running locally and the skep agent supports mesh reports.</small>
              {/if}
              {#if editing === name}
                <label>Remuda console address for {name}
                  <input type="url" autocomplete="off" placeholder="https://remuda.example.org" bind:value={draft} />
                </label>
                <small>Use the HTTPS site or a loopback HTTP address, without a path, credentials or token. Clear to forget.</small>
                <div><button disabled={!!draft && !proxyPage(draft)} onclick={() => remember(name)}>{draft ? "Save shortcut" : "Forget shortcut"}</button>
                  <button onclick={() => editing = ""}>Cancel</button></div>
              {:else}
                <div class="links">
                  {#if url}
                    <a href={url} target="_blank" rel="noopener noreferrer">Open API proxy ↗</a>
                    {#if url.startsWith("http://")}<a href={url.replace("#/proxy", "#/mesh")} target="_blank" rel="noopener noreferrer">Open mesh ↗</a>{/if}
                  {/if}
                  <button onclick={() => { editing = name; draft = address(name); }}>{url ? "Edit shortcut" : "Add Remuda shortcut"}</button>
                </div>
                {#if url}<small>{new URL(url).origin} · Mesh controls require a local console. Loopback opens this browser’s machine.</small>{/if}
              {/if}
              {#if storageError[name] === true}<small class="error">Browser storage is unavailable. This change only lasts until you leave the page.</small>{/if}
            </div>
          </div>
        {/if}
      {/each}
    </section>
  {:else if !router && !files}
    <Packages {stocks} failed={rows.flatMap(({ name, value }) => (value?.error ? [{ name, error: value.error }] : []))} />
  {/if}
{/if}

<style>
  .links { display: flex; gap: .75rem; align-items: center; flex-wrap: wrap; }
  .endpoint small { color: var(--soft); }
  .update { white-space: nowrap; }
  @media (width < 48rem) { .update { grid-column: 1 / -1; text-align: left; } }
  th small { display: block; font-weight: 600; }
  td small { display: block; color: var(--soft); font-weight: normal; }
</style>
