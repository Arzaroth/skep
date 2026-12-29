<script lang="ts">
  import { actions, confirmedUpdate, current, running, type Request, type Update } from "../lib/actions.svelte.ts";

  let { target, label, description }: { target: Exclude<Request, Update>; label: string; description?: string } = $props();
  const task = $derived(current(target));
  const confirmed = $derived(confirmedUpdate(target));
  const busy = $derived(running(target.machine));
</script>

<button
  aria-label={task || confirmed ? undefined : description}
  disabled={!!busy || !!task || confirmed}
  title={busy && !task ? "Another action is running on " + target.machine : undefined}
  onclick={() => (actions.selected = { ...target })}
>
  {#if task?.finished === null}<span class="working">{task.queued ? "Queued" : task.verb}…</span>
  {:else if task || confirmed}<span title="Waiting for the next report">Confirmed</span>
  {:else}
    {label}
  {/if}
</button>
