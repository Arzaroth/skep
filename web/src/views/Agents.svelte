<script lang="ts">
  import { canSync, enabled } from "../lib/actions.svelte.ts";
  import { category, overview, sections, settingLabel } from "../lib/agents.ts";
  import { count } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Setups } from "../lib/types.ts";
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

  function select(name: string, group = "") {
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
    <div><dt>In sync</dt><dd>{fleet.filter((m) => m.matches).length} / {names.length}</dd><small>Compared with {base}</small></div>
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
                {:else if one.matches}<span class="dot good">In sync</span>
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
          <div class="path"><strong>{file.agent}</strong> <span>{file.item || "Agent setup"}</span></div>
          {#if file.unreadable}<span class="error">Unreadable</span>
          {:else if diff}<span class="warn">{labels[diff.what]}</span>
          {:else}<span class="good">{base === machine.name ? "Installed" : "Matches"}</span>{/if}
        </header>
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
  .inventory { white-space: nowrap; }
  .cell { padding: .3rem .55rem; margin-left: -.55rem; background: transparent; }
  .chosen td, .cell:hover { background: var(--raised); }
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
