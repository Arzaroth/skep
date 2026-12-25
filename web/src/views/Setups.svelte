<script lang="ts">
  import type { Difference, Setups } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";

  const WHAT = { missing: "missing", extra: "only there", differs: "differs", unreadable: "cannot be read" };
  const KINDS: Record<string, string> = { "+ ": "ins", "- ": "del" };

  let { compared, lost }: { compared: Setups | null; lost: string | null } = $props();

  const machines = $derived(Object.entries(compared?.machines ?? {}));

  function byAgent(differences: Difference[]): [string, Difference[]][] {
    const agents = [...new Set(differences.map(({ agent }) => agent))];
    return agents.map((agent) => [agent, differences.filter((difference) => difference.agent === agent)]);
  }
</script>

<section class="setups">
  <h1>Agent setups</h1>
  {#if lost}<p class="error" role="status">{lost}. {compared ? "This comparison is old." : ""}</p>{/if}
  {#if !compared}
    {#if !lost}<p class="none">Reading.</p>{/if}
  {:else if !compared.baseline}
    <p>Choose the machine to compare with: <code>skep hub baseline &lt;machine></code></p>
  {:else if !compared.baseline_at}
    <p>{compared.baseline} has not sent its setup yet.</p>
  {:else}
    <p>
      Compared with <strong>{compared.baseline}</strong>, read <Ago at={compared.baseline_at} />. Nothing is changed.
    </p>
    {#each machines as [name, { at, differences }] (name)}
      <div class="setup">
        <h2>{name} <small>read <Ago {at} /></small></h2>
        {#each byAgent(differences) as [agent, own] (agent)}
          {#if !own[0]?.item}
            <p>{agent} is {own[0]?.what === "extra" ? "only set up there" : "not set up there"}.</p>
          {:else}
            <details>
              <summary>{agent}: {own.length} {own.length === 1 ? "difference" : "differences"}</summary>
              <ul>
                {#each own as { item, what, parts, lines }}
                  <li>
                    <strong>{item}</strong> {WHAT[what]}
                    {#if parts.length || lines.length}
                      <pre>{#each parts as part}{part.name}: {part.found ?? "nothing"} there, {part.wanted ?? "nothing"} wanted{"\n"}{/each}{#each lines as line}<svelte:element this={KINDS[line.slice(0, 2)] ?? "span"}>{line}{"\n"}</svelte:element>{/each}</pre>
                    {/if}
                  </li>
                {/each}
              </ul>
            </details>
          {/if}
        {:else}
          <p class="none">The same.</p>
        {/each}
      </div>
    {/each}
  {/if}
</section>
