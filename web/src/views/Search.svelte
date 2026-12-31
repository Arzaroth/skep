<script lang="ts">
  import Provider from "../parts/Provider.svelte";
  import { count } from "../lib/fleet.ts";
  import { finder, pieces, sessions } from "../lib/search.svelte.ts";
  import Ago from "../parts/Ago.svelte";
  import Choice from "../parts/Choice.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";

  const DAYS = [[0, "Any time"], [1, "Last day"], [7, "7 days"], [30, "30 days"]] as const;

  const replies = $derived(Object.entries(finder.replies ?? {}));
  const found = $derived(sessions(finder.replies ?? {}));
  const spaces = $derived([...new Set(replies.flatMap(([, reply]) => reply?.value?.spaces ?? []))]);
</script>

<Head title="Search">
  <Choice label="When" options={DAYS} bind:value={() => finder.days, (days) => { finder.days = days; finder.find(); }} />
  {#if spaces.length}
    <Choice
      label="Projects"
      options={[["", "Not kept apart"], ...spaces.filter((space) => space !== "other").map((space) => [space, space] as const)]}
      bind:value={() => finder.space, (space) => { finder.space = space; finder.find(); }}
    />
  {/if}
  {#snippet says()}
    {#if finder.replies}
      <span role="status">
        {#if found.length}<b>{count(found.length, "session")}</b> with {finder.words.join(" and ")}{:else}{finder.waiting.length ? "Nothing yet" : "Nothing was found"}{/if}{finder.waiting.length ? `, ${finder.waiting.join(", ")} still searching` : ""}.
      </span>
    {:else if finder.isAsking}
      <span role="status">Asking the machines.</span>
    {:else}
      Type words or "a phrase" in the field at the top. Every machine that allows it searches what you and your agents
      said. The words stay on that machine: the hub only passes the matches on, with secrets hidden, and keeps none.
    {/if}
  {/snippet}
</Head>

{#if finder.problem}<p class="error" role="status">{finder.problem}</p>{/if}
{#if finder.replies}
  {#each found as one (`${one.machine} ${one.agent} ${one.session}`)}
    <article class="session">
      <h2>{one.folder}</h2>
      <p class="from"><Name name={one.machine} /> <Provider name={one.agent} />{one.agent}, {one.matches} {one.matches === 1 ? "match" : "matches"}, <Ago at={one.at} /></p>
      {#each one.shown as said}
        <p>
          <b>{said.who}</b>
          {#each pieces(said.text, finder.words) as { text, isMatch }}{#if isMatch}<mark>{text}</mark>{:else}{text}{/if}{/each}
        </p>
      {/each}
      <code>{one.resume}</code>
    </article>
  {/each}
  <div class="notes">
    {#each replies as [name, reply] (name)}
      {#if reply?.error}<p>{name}: {reply.error}.</p>{/if}
      {#each reply?.value?.notes ?? [] as note}<p>{name}: {note}.</p>{/each}
    {/each}
  </div>
{/if}
