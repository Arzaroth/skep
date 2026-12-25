<script lang="ts">
  import { rows, type Cell } from "../lib/agents.ts";
  import { count } from "../lib/fleet.ts";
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
  const table = $derived(compared ? rows(compared) : []);
  const own = $derived(
    open ? (table.find(({ agent }) => agent === open?.agent)?.cells.get(open.machine)?.differences ?? []) : [],
  );
  const isOpen = (agent: string, machine: string) => open?.agent === agent && open.machine === machine;
  const toggle = (agent: string, machine: string) => (open = isOpen(agent, machine) ? null : { agent, machine });
</script>

<Head title="Agents" />

{#if lost}<p class="error" role="status">{lost}. {compared ? "This comparison is old." : ""}</p>{/if}
{#if !compared}
  {#if !lost}<p class="none">Reading.</p>{/if}
{:else if !compared.baseline}
  <p>Choose the machine to compare with: <code>skep hub baseline &lt;machine></code></p>
{:else if !compared.baseline_at}
  <p>{compared.baseline} has not sent its setup yet.</p>
{:else}
  <p class="none">
    The rules, skills, hooks and settings of each agent, compared with {compared.baseline}. Nothing is changed.
  </p>
  <div class="scroll block">
    <table>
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
            <td>
              {#if compared.baseline_agents.includes(agent)}<span class="dot good">Set up</span>
              {:else}<span class="dot absent">Not set up</span>{/if}
            </td>
            {#each cells as [machine, { state, differences }] (machine)}
              <td class="tight">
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
        <tr>
          <td><span>Read</span></td>
          <td><span><Ago at={compared.baseline_at} /></span></td>
          {#each machines as [name, { at }] (name)}<td><span><Ago {at} /></span></td>{/each}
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
      <ul>
        {#each own as { item, what, parts, lines }}
          <li>
            <details>
              <summary><strong>{item}</strong> {WHAT[what]}</summary>
              {#if parts.length || lines.length}
                <pre>{#each parts as part}{part.name}: {part.found ?? "nothing"} there, {part.wanted ?? "nothing"} wanted{"\n"}{/each}{#each lines as line}<svelte:element this={KINDS[line.slice(0, 2)] ?? "span"}>{line}{"\n"}</svelte:element>{/each}</pre>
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
