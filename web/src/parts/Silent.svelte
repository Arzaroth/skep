<script lang="ts">
  import { stateOf } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";

  let { machines }: { machines: Machine[] } = $props();

  const silent = $derived(machines.filter((machine) => stateOf(machine, hub.now) === "silent").map(({ name }) => name));
</script>

{#if silent.length}
  <p class="none more">{silent.join(", ")} {silent.length === 1 ? "is silent and" : "are silent and"} left out.</p>
{/if}
