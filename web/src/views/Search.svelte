<script lang="ts">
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
  const waiting = $derived(replies.filter(([, reply]) => reply === null).map(([name]) => name));

  function submit(event: SubmitEvent) {
    event.preventDefault();
    finder.find();
  }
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
</Head>

<form class="find" role="search" onsubmit={submit}>
  <input
    type="search"
    aria-label="What was said to an agent"
    placeholder={'Words said to an agent, or "a phrase"'}
    bind:value={finder.text}
  />
  <button disabled={!finder.text.trim()}>Search</button>
</form>

{#if finder.problem}<p class="error" role="status">{finder.problem}</p>{/if}
{#if finder.replies}
  <p class="none" role="status">
    {found.length ? count(found.length, "session") : waiting.length ? "Nothing yet" : "Nothing was found"}{waiting.length ? `, ${waiting.join(", ")} still searching` : ""}
  </p>
  {#each found as one (`${one.machine} ${one.agent} ${one.session}`)}
    <article class="session">
      <h2><Name name={one.machine} /> <small>{one.agent} in {one.folder}</small></h2>
      <span class="none">{one.matches} {one.matches === 1 ? "match" : "matches"}, <Ago at={one.at} /></span>
      {#each one.shown as said}
        <p>
          <b>{said.who}</b>
          {#each pieces(said.text, finder.words) as { text, isMatch }}{#if isMatch}<mark>{text}</mark>{:else}{text}{/if}{/each}
        </p>
      {/each}
      <code>{one.resume}</code>
    </article>
  {/each}
  {#each replies as [name, reply] (name)}
    {#if reply?.error}<p class="none">{name}: {reply.error}.</p>{/if}
    {#each reply?.value?.notes ?? [] as note}<p class="none">{name}: {note}.</p>{/each}
  {/each}
{:else if !finder.isAsking}
  <p class="none">
    Searches what you and your agents said on every machine that allows it. The words stay on the machine they were
    said on: the hub only passes the matches on, with secrets hidden, and keeps none.
  </p>
{/if}
