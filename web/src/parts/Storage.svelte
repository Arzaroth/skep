<script lang="ts">
  import { short, size } from "../lib/comb.ts";
  import type { Place, Storage } from "../lib/types.ts";
  import Ago from "./Ago.svelte";

  const SHOWN = 5;

  let { found }: { found: Storage } = $props();

  const total = $derived(found.places.reduce((sum, place) => sum + place.size, 0));
  const rest = $derived(found.places.slice(SHOWN));
</script>

{#snippet table(places: Place[])}
  <table>
    <tbody>
      {#each places as place (`${place.what} ${place.folder}`)}
        <tr>
          <td class="size">{size(place.size)}</td>
          <td><strong>{short(place.folder)}</strong></td>
          <td>{place.what}</td>
          <td class="age"><Ago at={place.used} /></td>
        </tr>
      {/each}
    </tbody>
  </table>
{/snippet}

{#if found.places.length || found.error}
  <div class="block">
    <div class="over"><h2>Worth cleaning</h2></div>
    {#if found.error}
      <p class="error">{found.error}</p>
    {:else}
      <p class="none">{size(total)} in build output and merged worktrees, read <Ago at={found.read_at} /></p>
    {/if}
    {@render table(found.places.slice(0, SHOWN))}
    {#if rest.length}
      <details>
        <summary>{rest.length} smaller {rest.length === 1 ? "one" : "ones"}</summary>
        {@render table(rest)}
      </details>
    {/if}
  </div>
{/if}
