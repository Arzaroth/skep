<script lang="ts">
  import ActionButton from "../parts/ActionButton.svelte";
  import { enabled, canSync } from "../lib/actions.svelte.ts";
  import { rows, type Cell } from "../lib/agents.ts";
  import { count } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Setups } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";

  const WHAT = { missing: "missing", extra: "only there", differs: "differs", unreadable: "cannot be read" };
  const KINDS: Record<string, string> = { "+ ": "ins", "- ": "del" };
  const SAYS: Record<Exclude<Cell["state"], "differs">, [string, string]> = {
    same: ["good", "The same"],
    missing: ["bad", "Not set up"],
    extra: ["warn", "Only here"],
    absent: ["absent", "Not set up"],
    unreadable: ["bad", "Cannot be read"],
  };

  let { compared, lost }: { compared: Setups | null; lost: string | null } = $props();

  let open = $state<{ agent: string; machine: string } | null>(null);

  const machines = $derived(Object.entries(compared?.machines ?? {}));
  let wanted = $state("");
  const names = $derived(machines.map(([name]) => name).sort());
  const selected = $derived(names.includes(wanted) ? wanted : "");

  async function choose() {
    await hub.chooseBaseline(selected);
    if (!hub.setupsLost) {
      wanted = "";
      open = null;
    }
  }

  const differing = $derived(machines.reduce((sum, [, { differences }]) => sum + differences.length, 0));
  const table = $derived(compared ? rows(compared) : []);
  const own = $derived(
    open ? (table.find(({ agent }) => agent === open?.agent)?.cells.get(open.machine)?.differences ?? []) : [],
  );
  const isOpen = (agent: string, machine: string) => open?.agent === agent && open.machine === machine;
  const toggle = (agent: string, machine: string) => (open = isOpen(agent, machine) ? null : { agent, machine });
</script>

<Head title="Agents">
  {#if names.length}
    <select aria-label="Comparison baseline" disabled={hub.savingBaseline} bind:value={() => selected, (value) => (wanted = value)}>
      <option value="">{compared?.baseline ? "Change baseline…" : "Choose a baseline…"}</option>
      {#each names as name (name)}<option value={name}>{name}</option>{/each}
    </select>
    <button class={hub.savingBaseline ? "working" : "apply"} disabled={!selected || hub.savingBaseline} onclick={choose}>
      {hub.savingBaseline ? "Saving…" : "Set baseline"}
    </button>
  {/if}
  {#snippet says()}
    {#if compared?.baseline && compared.baseline_at}
      <span role="status">Comparing agent files with <b>{compared.baseline}</b>.</span>
      <b>{count(differing, "difference")}</b> found. Changing the baseline leaves the agent files untouched.
    {/if}
  {/snippet}
</Head>

{#if lost}<p class="error" role="status">{lost}. {compared ? "This comparison is old." : ""}</p>{/if}
{#if !compared}
  {#if !lost}<p class="none">Reading.</p>{/if}
{:else if !compared.baseline}
  <p>{names.length ? "Choose a machine to compare the others with. This leaves the agent files untouched." : "No machine has sent its setup yet."}</p>
{:else if !compared.baseline_at}
  <p>{compared.baseline} has not sent its setup yet.</p>
{:else}
  <div class="scroll">
    <table class="setups">
      <thead>
        <tr>
          <th>Agent</th>
          <th><Name name={compared.baseline} /></th>
          {#each machines as [name] (name)}<th><Name {name} /></th>{/each}
        </tr>
      </thead>
      <tbody>
        {#each table as { agent, cells } (agent)}
          <tr>
            <td><strong>{agent}</strong></td>
            <td data-label={compared.baseline}>
              {#if compared.baseline_agents.includes(agent)}<span class="dot good">Set up</span>
              {:else}<span class="dot absent">Not set up</span>{/if}
            </td>
            {#each cells as [machine, { state, differences }] (machine)}
              <td data-label={machine}>
                {#if state === "differs"}
                  <button class="pick" aria-expanded={isOpen(agent, machine)} onclick={() => toggle(agent, machine)}>
                    <span class="dot warn">{count(differences.length, "difference")}</span>
                  </button>
                {:else}
                  <span class="dot {SAYS[state][0]}">{SAYS[state][1]}</span>
                {/if}
              </td>
            {/each}
          </tr>
        {/each}
        <tr class="none">
          <td>Read</td>
          <td data-label={compared.baseline}><Ago at={compared.baseline_at} /></td>
          {#each machines as [name, { at }] (name)}<td data-label={name}><Ago {at} /></td>{/each}
        </tr>
      </tbody>
    </table>
  </div>
  {#if open && own.length}
    <section class="block setup">
      <div class="over">
        <h2>{open.agent} on {open.machine} <small>compared with {compared.baseline}</small></h2>
        <button class="quiet" onclick={() => (open = null)}>Close</button>
      </div>
      <p class="none">Apply individual model and preference changes below. Hidden values, skills and instructions can only be compared.</p>
      <ul>
        {#each own as { item, what, parts, lines }}
          <li>
            <details>
              <summary><strong>{item}</strong> {WHAT[what]}</summary>
              {#if parts.length || lines.length}
                <pre>{#each parts as part}{part.name}: {part.found ?? "nothing"} there, {part.wanted ?? "nothing"} wanted{"\n"}{/each}{#each lines as line}<svelte:element this={KINDS[line.slice(0, 2)] ?? "span"}>{line}{"\n"}</svelte:element>{/each}</pre>
                {#if item && !lost && enabled(open.machine)}
                  {#each parts as part}
                    {#if canSync(open.agent, item, part)}
                      <ActionButton label={"Apply " + part.name} target={{
                        machine: open.machine, kind: "sync",
                        setting: { baseline: compared.baseline, agent: open.agent, item, part },
                      }} />
                    {/if}
                  {/each}
                {/if}
              {:else}
                <p class="none">{what === "missing" ? `It is on ${compared.baseline} only.` : `It is not on ${compared.baseline}.`}</p>
              {/if}
            </details>
          </li>
        {/each}
      </ul>
    </section>
  {/if}
{/if}
