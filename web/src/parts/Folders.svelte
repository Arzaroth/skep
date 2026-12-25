<script lang="ts">
  import { short, size } from "../lib/comb.ts";
  import { byKind, places } from "../lib/fleet.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "./Ago.svelte";
  import Choice from "./Choice.svelte";
  import Meter from "./Meter.svelte";
  import Name from "./Name.svelte";

  const STEP = 15;

  let { machines }: { machines: Machine[] } = $props();

  let shown = $state(STEP);
  let wanted = $state("");

  const isFleet = $derived(machines.length > 1);
  const all = $derived(places(machines));
  const kinds = $derived(byKind(all));
  const kind = $derived(kinds.some(([what]) => what === wanted) ? wanted : "");
  const picked = $derived(all.filter(({ what }) => !kind || what === kind));
  const biggest = $derived(picked[0]?.size ?? 0);
  const failed = $derived(
    machines.flatMap(({ name, report }) => (report?.storage?.error ? [`${name}: ${report.storage.error}`] : [])),
  );
</script>

<section class="block">
  <div class="over">
    <h2>Worth cleaning <small>{size(all.reduce((sum, place) => sum + place.size, 0))}</small></h2>
    {#if kinds.length > 1}
      <Choice
        label="Kind of folder"
        options={[["", "All"], ...kinds.map(([what, bytes]) => [what, `${what} ${size(bytes)}`] as const)]}
        bind:value={() => kind, (kind) => (wanted = kind)}
      />
    {/if}
  </div>
  {#each failed as text}<p class="error">{text}</p>{/each}
  {#if picked.length}
    <table class="cards">
      <tbody>
        {#each picked.slice(0, shown) as place (`${place.machine} ${place.what} ${place.folder}`)}
          <tr>
            <td class="wrap"><strong>{short(place.folder)}</strong></td>
            {#if isFleet}<td><Name name={place.machine} /></td>{/if}
            <td>{place.what}</td>
            <td class="wide">
              <div class="gauge">
                <b>{size(place.size)}</b><small></small>
                <Meter name="Size of {short(place.folder)}" share={biggest ? place.size / biggest : 0} />
              </div>
            </td>
            <td class="age"><Ago at={place.used} /></td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if picked.length > shown}
      <button class="more" onclick={() => (shown += STEP * 2)}>Show {Math.min(STEP * 2, picked.length - shown)} more</button>
    {/if}
  {:else if !failed.length}
    <p class="none">There is nothing large to clean.</p>
  {/if}
</section>
