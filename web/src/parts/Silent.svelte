<script lang="ts">
  import { stateOf, STATES } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";

  let { machines }: { machines: Machine[] } = $props();

  const left = $derived(
    machines.flatMap((machine) => {
      const state = stateOf(machine, hub.now);
      return state === "silent" || state === "broken" || state === "new" ? [`${machine.name} (${STATES[state].toLowerCase()})`] : [];
    }),
  );
</script>

{#if left.length}<span class="error">Not counted: {left.join(", ")}.</span>{/if}
