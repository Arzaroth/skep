<script lang="ts">
  import { actions, confirmedUpdate, current, running, type Request } from "../lib/actions.svelte.ts";

  let { target, label, description }: { target: Request; label: string; description?: string } = $props();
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
    {#if target.kind === "update"}
      <svg aria-hidden="true" width="15" height="15" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round">
        <path d="M10 13V3m-4 4 4-4 4 4M3 12v4h14v-4" />
      </svg>
    {/if}
  {/if}
</button>
