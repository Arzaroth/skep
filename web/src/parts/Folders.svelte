<script lang="ts">
  import ActionButton from "./ActionButton.svelte";
  import { withPendingCleanup, canClean } from "../lib/actions.svelte.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { short, size } from "../lib/comb.ts";
  import { byKind } from "../lib/fleet.ts";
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
  const all = $derived(withPendingCleanup(machines));
  const kinds = $derived(byKind(all));
  const kind = $derived(kinds.some(([what]) => what === wanted) ? wanted : "");
  const picked = $derived(all.filter(({ what }) => !kind || what === kind));
  const offers = $derived(picked.some((place) => place.targets?.length && canClean(place.machine)));
  const biggest = $derived(picked[0]?.size ?? 0);
  const failed = $derived(
    machines.flatMap(({ name, report }) => (report?.storage?.error ? [`${name}: ${report.storage.error}`] : [])),
  );
</script>

<section class="block">
  <div class="over">
    <h2>Worth cleaning{#if all.length}{" "}<small>{size(all.reduce((sum, place) => sum + place.size, 0))}</small>{/if}</h2>
    {#if kinds.length > 1}
      <Choice
        label="Kind of folder"
        options={[["", "All"], ...kinds.map(([what]) => [what, what] as const)]}
        bind:value={() => kind, (kind) => (wanted = kind)}
      />
    {/if}
  </div>
  {#each failed as text}<p class="error">{text}</p>{/each}
  {#if picked.length}
    <table class="rows">
      <thead>
        <tr><th>Folder</th>{#if isFleet}<th>Machine</th>{/if}<th>Holds</th><th>Size</th><th class="number">Last used</th>{#if offers}<th class="number">Cleanup</th>{/if}</tr>
      </thead>
      <tbody>
        {#each picked.slice(0, shown) as place (`${place.machine} ${place.what} ${place.folder}`)}
          <tr>
            <td class="main path">{short(place.folder)}</td>
            {#if isFleet}<td><Name name={place.machine} /></td>{/if}
            <td>{place.what}</td>
            <td class="wide sized">
              <Meter tint="tint-{hub.looks.get(place.machine)?.tint ?? 1}" name="Size of {short(place.folder)}" share={biggest ? place.size / biggest : 0} />
              <b>{size(place.size)}</b>
            </td>
            <td class="age"><Ago at={place.used} /></td>
            {#if offers}
              <td class="number">
                {#if place.targets?.length && canClean(place.machine)}
                  {const targets = $derived(place.targets)}
                  <ActionButton label="Clean up" description="Clean up {place.what} in {place.folder} on {place.machine}"
                    target={{ machine: place.machine, kind: "clean", what: place.what, targets, place }} />
                {/if}
              </td>
            {/if}
          </tr>
        {/each}
      </tbody>
    </table>
    {#if machines.some(({ report }) => report?.controls && !report.cleanup)}
      <p class="none about">To enable deletion on a machine, set <code>allow_cleanup = true</code> under <code>[storage]</code> in its skep config.</p>
    {:else if !offers && machines.some(({ report }) => report?.cleanup && report.controls)}
      <p class="none about">Only ignored output and clean, merged worktrees on available machines can be deleted.</p>
    {/if}
    {#if picked.length > shown}
      <button class="more" onclick={() => (shown += STEP * 2)}>Show {Math.min(STEP * 2, picked.length - shown)} more</button>
    {/if}
  {:else if !failed.length}
    <p class="none">{machines.some(({ report }) => report?.storage) ? "There is nothing large to clean." : "No folder was measured yet."}</p>
  {/if}
</section>
