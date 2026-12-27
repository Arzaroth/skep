<script lang="ts">
  import { onDestroy } from "svelte";
  import { actions, forgetActions, type Operation } from "../lib/actions.svelte.ts";
  import { hub } from "../lib/hub.svelte.ts";

  function dismiss(task: Operation) {
    task.hidden = true;
  }

  $effect(() => {
    const keep = actions.tasks.filter((task) => {
      if (task.finished === null) return true;
      if (task.problem) return !task.hidden;
      return hub.now - task.finished < (["sync", "load", "unload"].includes(task.target.kind) ? 80 : 20);
    });
    if (keep.length !== actions.tasks.length) actions.tasks = keep;
  });
  onDestroy(forgetActions);
</script>

<div class="operations" aria-live="polite">
  {#each actions.tasks as task (task)}
    {#if !task.hidden && (task.finished === null || task.problem || hub.now - task.finished < 6)}
      <div class="operation">
        <div>
          <strong>{task.target.machine}</strong>
          {#if task.finished === null}
            <span class="working">{task.queued ? "Queued" : task.verb}…</span>
            <span class="none" aria-hidden="true">{Math.max(0, Math.floor(hub.now - task.started))}s</span>
          {:else if task.problem}
            <span class="error">Not confirmed</span>
          {:else}
            <span class="good">{task.target.kind === "clean" ? "Folder deleted" : "Action confirmed"}</span>
          {/if}
          <div class="subject">{task.subject}</div>
          {#if task.problem}
            <p role="alert">{task.problem}</p>
            {#if task.steps.length > 1}<p>{task.confirmed} confirmed · {task.steps.length - task.attempted} skipped</p>{/if}
          {/if}
        </div>
        {#if task.finished !== null}<button onclick={() => dismiss(task)}>Dismiss</button>{/if}
      </div>
    {/if}
  {/each}
</div>

<style>
  .operations {
    position: fixed;
    bottom: 1rem;
    left: var(--side);
    z-index: 4;
    max-height: 35dvh;
    overflow: auto;
    max-width: min(32rem, 100% - var(--side) * 2);
    border-radius: var(--round);
    box-shadow: 0 6px 24px rgb(0 0 0 / 24%);
    background: var(--raised);
  }
  .operation { display: flex; align-items: center; gap: 1rem; padding: 0.8rem 1rem; overflow-wrap: anywhere; }
  .operation + .operation { border-top: 1px solid var(--edge); }
  .operation > div { flex: 1; }
  span { margin-left: 0.4rem; }
  .subject { color: var(--soft); font-size: 0.93rem; }
  button { background: var(--ground); }
  button:hover { background: var(--edge); }
</style>
