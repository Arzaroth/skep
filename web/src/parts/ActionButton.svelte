<script lang="ts">
  import { actions, current, running, type Request } from "../lib/actions.svelte.ts";

  let { target, label, description }: { target: Request; label: string; description?: string } = $props();
  const task = $derived(current(target));
  const busy = $derived(running(target.machine));
</script>

<button
  aria-label={task ? undefined : description}
  disabled={!!busy || !!task}
  title={busy && !task ? "Another action is running on " + target.machine : undefined}
  onclick={() => (actions.selected = { ...target })}
>
  {#if task?.finished === null}<span class="working">{task.verb}…</span>
  {:else if task}<span title="Waiting for the next report">Confirmed</span>
  {:else}{label}{/if}
</button>
