<script lang="ts">
  import Provider from "../parts/Provider.svelte";
  import { canSync, enabled } from "../lib/actions.svelte.ts";
  import { ask } from "../lib/api.ts";
  import { category, handoff, overview, sections, settingLabel } from "../lib/agents.ts";
  import { count } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { DriftRule, Setups } from "../lib/types.ts";
  import ActionButton from "../parts/ActionButton.svelte";
  import Ago from "../parts/Ago.svelte";
  import Choice from "../parts/Choice.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";

  let { compared, lost }: { compared: Setups | null; lost: string | null } = $props();
  const names = $derived(Object.keys(compared?.machines ?? {}).sort());
  const fleet = $derived(compared ? overview(compared) : []);
  const base = $derived(compared?.baseline);
  let wanted = $state("");
  let picked = $state("");
  let filter = $state("");
  let agent = $state("");
  const machine = $derived(fleet.find((m) => m.name === picked) ?? fleet.find((m) => m.name !== base && m.changes.length) ?? fleet[0]);
  const agents = $derived([...new Set(machine?.list.map((f) => f.agent))]);
  const active = $derived(agents.includes(agent) ? agent : "");
  const section = $derived(filter || (machine?.changes.length ? "Changes" : "All"));
  const shown = $derived(section === "Changes" && !active ? machine?.changes ?? [] :
    machine?.list.filter((file) => (!active || active === file.agent) &&
      (section === "All" || (section === "Changes" ? file.change || file.unreadable : category(file.item) === section))) ?? []);
  const kinds: Record<string, string> = { "+ ": "ins", "- ": "del" };
  const display = (value: string | null) => value === null ? "Not set" : value.startsWith("content #") ? "Different" : value;
  const labels = { missing: "Missing", extra: "Only here", unreadable: "Unreadable", differs: "Changed" };

  let platform = $state("");
  let prefix = $state("");
  let copied = $state("");
  let copying = 0;
  const environment = $derived(compared?.inventory?.[machine?.name ?? ""]?.environment ?? {});
  const tags = $derived([...new Set(Object.values(compared?.inventory ?? {}).flatMap((one) => one.environment?.platforms?.split(",") ?? []))]);
  const changes = $derived(shown.filter((one) => one.change && !one.unreadable && one.change.what !== "unreadable"));
  function save(rule: Partial<DriftRule>, remove = false) {
    return hub.saveComparison(() => ask<Setups>("/api/drift-rule", { rule, remove }, { "X-Skep-Action": "drift-rule" }));
  }

  async function copy(files: typeof changes) {
    if (!machine || !base) return;
    const target = machine.name;
    const request = ++copying;
    const task = handoff(target, base, files);
    try {
      await navigator.clipboard.writeText(task);
      if (request === copying && machine?.name === target) copied = "Copied task for " + target;
    } catch {
      if (request === copying && machine?.name === target) copied = task;
    }
  }

  function select(name: string, group = "") {
    copying++;
    copied = "";
    picked = name;
    filter = group;
    agent = "";
  }

  async function choose() {
    await hub.chooseBaseline(wanted);
    if (!hub.setupsLost) {
      wanted = "";
      select("");
    }
  }
</script>

<Head title="Agents">
  {#if names.length}
    <select aria-label="Comparison baseline" disabled={hub.savingBaseline} bind:value={wanted}>
      <option value="">{base ? "Change baseline…" : "Choose a baseline…"}</option>
      {#each names as name (name)}<option value={name}>{name}</option>{/each}
    </select>
    <button class={hub.savingBaseline ? "working" : "apply"} disabled={!names.includes(wanted) || hub.savingBaseline} onclick={choose}>
      {hub.savingBaseline ? "Saving…" : "Set baseline"}
    </button>
  {/if}
  {#snippet says()}
    {#if base && compared?.baseline_at}Comparing installed files with <b>{base}</b>. Changing the baseline leaves the files untouched.{/if}
  {/snippet}
</Head>
{#if lost}<p class="error" role="status">{lost}. {compared ? "This comparison is old." : ""}</p>{/if}
{#if !compared}
  {#if !lost}<p class="none">Reading setups…</p>{/if}
{:else if !base}
  <p>{names.length ? "Choose a machine to compare the others with." : "No machine has sent its setup yet."}</p>
{:else if !compared.baseline_at}
  <p>{base} has not sent its setup yet.</p>
{:else if machine}
  <dl class="readings">
    <div><dt>Reporting</dt><dd>{fleet.length}</dd><small>{count(fleet.length, "machine")}</small></div>
    <div><dt>No open differences</dt><dd>{fleet.filter((m) => m.matches).length} / {names.length}</dd><small>Compared with {base}</small></div>
    {#if compared.inventory?.[base]}
      <div><dt>Instructions</dt><dd>{fleet[0]?.counts[0]?.total}</dd><small>On {base}</small></div>
      <div><dt>Skills</dt><dd>{new Set(fleet[0]?.list.filter((f) => f.item.startsWith("skills/")).map((f) => f.item)).size}</dd><small>Distinct names on {base}</small></div>
    {/if}
  </dl>
  <div class="scroll">
    <table class="inventory">
      <thead>
        <tr><th>Machine</th><th>Compared with {base}</th>{#each sections as title}<th>{title}</th>{/each}<th class="number">Read</th></tr>
      </thead>
      <tbody>
        {#each fleet as one (one.name)}
          <tr class={{ chosen: one.name === machine.name }}>
            <td><Name name={one.name} /></td>
            <td>
              <button class="pick" aria-pressed={one.name === machine.name} onclick={() => select(one.name)}>
                {#if one.name === base}Baseline
                {:else if one.changes.length}<span class="dot warn">{count(one.changes.length, "difference")}</span>
                {:else if one.unavailable}Installation unknown
                {:else if one.absent}No installed agents
                {:else if one.matches}<span class="dot good">No open differences</span>
                {:else}No inventory{/if}
              </button>
            </td>
            {#each one.counts as group}
              <td><button class="cell" aria-label="{one.name} {group.title}, {group.total ?? 'unknown'} installed, {group.differences} differences"
                onclick={() => select(one.name, group.title)}>
                {#if group.differences}<span class="warn">{group.differences} {group.differences === 1 ? "differs" : "differ"}</span>
                {:else if group.total}<span class="dot good">{group.total}</span>
                {:else}<span class="none">{group.total ?? "Unknown"}</span>{/if}
              </button></td>
            {/each}
            <td class="number none">{#if one.at}<Ago at={one.at} />{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>

  <section class="block setup">
    <div class="over">
      <h2><Name name={machine.name} /> <small>{machine.name === base ? "Baseline" : "compared with " + base}</small></h2>
      <div class="picks">
        <select aria-label="Agent" bind:value={() => active, (name) => (agent = name)}>
          <option value="">All agents</option>
          {#each agents as name}<option value={name}>{name}</option>{/each}
        </select>
        <Choice label="Show files" options={["Changes", "All", ...sections].map((s) => [s, s] as const)}
          bind:value={() => section, (s) => (filter = s)} />
      </div>
    </div>

    {#if environment.platforms}
      <p class="none">Platforms · {environment.platforms.split(",").join(", ")}</p>
      {#each ["absent", "unknown"] as state}
        {const tools = $derived(Object.keys(environment).filter((key) => environment[key] === state))}
        {#if tools.length}<p class={state === "absent" ? "none" : "warn"}>{state === "absent" ? "Skipped here (not installed)" : "Installation unknown, still compared"} · {tools.join(", ")}</p>{/if}
      {/each}
    {/if}
    {#if machine.name !== base && changes.length}
      <div class="picks">
        <button disabled={!!lost} onclick={() => copy(changes)}>Copy task for agent ({changes.length})</button>
        {#if active}<button disabled={!!lost || hub.savingBaseline} onclick={() => save({ machine: machine.name, agent: active })}>Ignore {active} on {machine.name}</button>{/if}
      </div>
      {#if copied}<textarea aria-label="Agent task" readonly rows={copied.includes("\n") ? 6 : 1} value={copied}></textarea>{/if}
    {/if}
    <details class="rules">
      <summary>Comparison rules ({compared.rules?.length ?? 0})</summary>
      <p>Accept hides a difference until either file changes. Ignore hides the file or selected agent on this machine until restored. Unreadable files stay visible.</p>
      {#each compared.rules ?? [] as rule}
        <p>{rule.platform ? rule.item + "* only on " + rule.platform : [rule.machine, rule.agent, rule.item, rule.fingerprint ? "Accepted" : "Ignored"].filter(Boolean).join(" · ")}
          <button disabled={!!lost || hub.savingBaseline} onclick={() => save(rule, true)}>Remove rule</button></p>
      {/each}
      {#if tags.length}
        <p>Skills named for a baseline platform (the exact name or a hyphenated suffix) are scoped automatically. Add a prefix to scope another family of skills. This applies across agents, shared links and local checkouts.</p>
        <div class="picks">
          <input aria-label="Skill name prefix" placeholder="Skill name prefix" bind:value={prefix} />
          <select aria-label="Required platform" bind:value={platform}>
            <option value="">Only on…</option>
            {#each tags as tag}<option value={tag}>{tag}</option>{/each}
          </select>
          <button disabled={!!lost || hub.savingBaseline || !prefix.trim() || !tags.includes(platform)}
            onclick={() => save({ platform, item: "skills/" + prefix.trim() })}>Add rule</button>
        </div>
      {/if}
    </details>
    {#if Object.keys(machine.source).length}
      <div class="sources">
        {#each Object.entries(machine.source) as [name, repo]}
          <span><b>{name}</b> <span class={repo.checkout === "Matches upstream" ? "good" : "warn"}>{repo.checkout}</span></span>
        {/each}
        {#if machine.skills.length}
          <details>
            <summary>{machine.skills.length - machine.issues.length} of {machine.skills.length} skills match the local checkout</summary>
            {#each machine.skills as [path, status]}<p class="path">{path.slice(7)} <b class={status === "Matches" ? "good" : "warn"}>{status}</b></p>{/each}
          </details>
        {/if}
        <small>Git uses the last fetched upstream.</small>
      </div>
    {:else}
      <p class="none about">No checkout information reported. Only installed files can be compared.</p>
    {/if}
    {#if !compared.inventory?.[machine.name]}<p class="none">This hub reports differences only. File totals are unavailable.</p>{/if}
    {#each shown as file (JSON.stringify([file.agent, file.item]))}
      {const diff = $derived(file.change)}
      <article>
        <header>
          <div class="path"><strong><Provider name={file.agent} />{file.agent}</strong> <span>{file.item || "Agent setup"}</span></div>
          {#if file.unreadable}<span class="error">Unreadable</span>
          {:else if diff}<span class="warn">{labels[diff.what]}</span>
          {:else}<span class="good">{base === machine.name ? "Installed" : "No open difference"}</span>{/if}
        </header>
        {#if diff && !file.unreadable && diff.what !== "unreadable" && diff.item && !lost}
          {const rule = $derived({ machine: machine.name, agent: file.agent, item: file.item })}
          <div class="picks">
            {#if diff.fingerprint}<button disabled={hub.savingBaseline} onclick={() => save({ ...rule, fingerprint: diff.fingerprint })}>Accept difference</button>{/if}
            <button disabled={hub.savingBaseline} onclick={() => save(rule)}>Ignore here</button>
            <button onclick={() => copy([file])}>Copy task</button>
          </div>
        {/if}
        {#if file.aliases?.length}<p class="none">Also linked by {file.aliases.join(", ")}.</p>{/if}
        {#if diff?.parts.length}
          <div class="fields captions"><span>Setting or file</span><span>{machine.name}</span><span>{base} (baseline)</span></div>
          {#each diff.parts as part}
            <div class="fields">
              <strong title={part.name}>{settingLabel(part.name)}</strong>
              <span><small>{machine.name}</small>{display(part.found)}</span>
              <span><small>{base} (baseline)</small>{display(part.wanted)}</span>
              {#if file.item && !lost && enabled(machine.name) && canSync(file.agent, file.item, part)}
                <ActionButton label="Apply" description="Apply {settingLabel(part.name)} from {base} to {machine.name}"
                  target={{ machine: machine.name, kind: "sync", setting: { baseline: base, agent: file.agent, item: file.item, part } }} />
              {/if}
            </div>
          {/each}
        {/if}
        {#if diff?.lines.length}
          <pre>{#each diff.lines as line}<svelte:element this={kinds[line.slice(0, 2)] ?? "span"}>{line}{"\n"}</svelte:element>{/each}</pre>
        {/if}
      </article>
    {:else}
      <p class="none about">{section === "Changes" ? "No differences for this selection." : "No files reported for this selection."}</p>
    {/each}
  </section>
{/if}

<style>
  .rules { margin-block: 1rem; }
  .rules summary { cursor: pointer; }
  .rules p, article .picks { margin-block: .6rem; }
  textarea { width: 100%; color: inherit; background: transparent; }
  .inventory { white-space: nowrap; }
  .cell { padding: .3rem .55rem; margin-left: -.55rem; background: transparent; }
  .chosen td, .cell:hover { background: var(--glint); }
  .chosen td:first-child { box-shadow: inset 3px 0 var(--honey); padding-left: .75rem; }
  .chosen .cell:hover { background: var(--edge); }
  .sources, article header { display: flex; align-items: baseline; flex-wrap: wrap; gap: .5rem 1.5rem; }
  .sources { padding-block: .85rem 1rem; font-size: .94rem; }
  .sources b { margin-right: .4rem; }
  .sources small { margin-left: auto; }
  article { border-top: 1px solid var(--edge); padding-block: .85rem; overflow-wrap: anywhere; }
  article header { justify-content: space-between; }
  article header strong { margin-right: .75rem; }
  article header .path span, small, .captions { color: var(--soft); }
  .fields { display: grid; align-items: center; grid-template-columns: 2fr 1.5fr 1.5fr 5.5rem; gap: .6rem 1.5rem; padding: .6rem .85rem; background: var(--raised); }
  .fields strong { font-weight: 500; }
  .fields span:nth-child(3) { color: var(--honey-ink); }
  .fields :global(button) { background: var(--ground); }
  .fields :global(button:enabled:hover) { background: var(--honey); color: var(--bar-ink); }
  .fields small { display: none; }
  .captions { padding-bottom: 0; font-size: .88rem; margin-top: .8rem; }
  @media (width < 44rem) {
    .fields { margin-top: .6rem; grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .fields strong { grid-column: 1 / -1; }
    .captions { display: none; }
    .fields small { display: block; }
    .fields :global(button) { grid-column: 1 / -1; }
  }
</style>
