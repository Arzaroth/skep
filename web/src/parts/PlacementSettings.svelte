<script lang="ts">
  import { ask, reason } from "../lib/api.ts";
  import { availability, placementRule } from "../lib/fleet.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine, Placement } from "../lib/types.ts";
  import Choice from "./Choice.svelte";

  let dialog: HTMLDialogElement;
  let sender = $state("");
  let revision = $state<number>();
  let before = $state.raw<Placement>();
  let enabled = $state(false);
  let mode = $state<"order" | "balance">("order");
  let workers = $state<string[]>([]);
  let projects = $state("");
  let tasks = $state("");
  let pending = $state(false);
  let problem = $state("");
  const machines = $derived(hub.state?.machines ?? []);
  const candidates = $derived(machines.filter(m => m.sharing && m.name !== sender));
  const after = $derived(before && placementRule(before, enabled, mode === "balance", workers, projects, tasks));

  export function open(machine: Machine) {
    if (pending || !machine.placement) return;
    sender = machine.name;
    revision = machine.placement_revision;
    before = machine.placement;
    enabled = before.enabled;
    mode = before.balance ? "balance" : "order";
    workers = [...before.workers];
    projects = before.projects.join("\n");
    tasks = before.tasks.join("\n");
    problem = "";
    dialog.showModal();
  }

  async function save() {
    if (pending || !before || !after) return;
    pending = true;
    problem = "";
    try {
      await ask("/api/placement", { machine: sender, revision, before, after }, { "X-Skep-Action": "placement" });
      await hub.refresh();
      dialog.close();
    } catch (error) {
      problem = reason(error);
    } finally {
      pending = false;
    }
  }
</script>

<dialog bind:this={dialog} aria-label={"Placement from " + sender} oncancel={(event) => { if (pending) event.preventDefault(); }}>
  <form onsubmit={(e) => { e.preventDefault(); void save(); }}>
    <h2>Job placement · {sender}</h2>
    <label><input type="checkbox" bind:checked={enabled} disabled={pending} /> Automatically send matching CPU jobs</label>
    {#if machines.find(m => m.name === sender)?.sharing?.disabled}
      <p class="error">Job sharing is off. These rules take effect when sharing resumes.</p>
    {/if}
    {#if enabled}
      <fieldset disabled={pending}>
        <legend>Preferred workers</legend>
        <Choice label="Worker selection" options={[["order", "In order"], ["balance", "Most free RAM"]]} bind:value={mode} />
        {#each workers as name, index (name)}
          {const worker = $derived(candidates.find(m => m.name === name))}
          <div class="worker">
            <span>{mode === "order" ? (index + 1) + ". " : ""}<b>{name}</b>
              <small>{worker ? availability(worker, hub.now) : "removed"}</small>
            </span>
            {#if mode === "order" && index > 0}
              <button type="button" aria-label={"Move " + name + " up"} onclick={() => workers.splice(index - 1, 2, name, workers[index - 1]!)}>↑</button>
            {/if}
            <button type="button" aria-label={"Remove " + name} onclick={() => workers.splice(index, 1)}>Remove</button>
          </div>
        {/each}
        <div class="options">
          {#each candidates.filter(m => !workers.includes(m.name)) as machine (machine.name)}
            <button type="button" onclick={() => workers.push(machine.name)}>+ {machine.name}</button>
          {/each}
        </div>
        <p>Only ready workers that accept the project and match the platform can run a job. If none fit, it stays on {sender}.</p>
        <label class="list">Exact Git origins · one per line
          <textarea rows="2" required bind:value={projects} placeholder="host/owner/repo" spellcheck="false"></textarea>
        </label>
        <label class="list">Sandbox-safe tasks · one per line
          <textarea rows="3" required bind:value={tasks} placeholder="program target" spellcheck="false"></textarea>
        </label>
        <p>Enter the exact words after <code>--</code>. Use only letters, digits, spaces and <code>._-:</code>. Never include secrets. Every task applies to every origin above.</p>
        <p>Workers receive Git history and uncommitted files. Choose tasks that need no input, ignored files, local services or outputs back. Check tools and network access on each worker first.</p>
      </fieldset>
    {/if}
    <p>GPU jobs stay local. Use <code>--local</code> or <code>--on</code> to override placement for one run.</p>
    {#if problem}<p class="error" role="alert">{problem}</p>{/if}
    <footer>
      <button type="button" disabled={pending} onclick={() => dialog.close()}>Cancel</button>
      <button class="apply" type="submit" disabled={pending || !after}>{pending ? "Saving…" : "Save placement"}</button>
    </footer>
  </form>
</dialog>

<style>
  dialog {
    margin: auto;
    border: 1px solid var(--edge);
    background: var(--ground);
    color: var(--ink);
    border-radius: var(--round);
    width: min(36rem, 94vw);
    padding: clamp(1rem, 4vw, 1.6rem);
    overflow-wrap: anywhere;
  }
  dialog::backdrop { background: rgb(0 0 0 / 40%); }
  form, fieldset, .list { display: grid; gap: .75rem; min-width: 0; }
  fieldset { border: none; padding: 0; }
  legend { margin-bottom: .6rem; font-weight: 600; }
  p:not(.error), small { color: var(--soft); font-size: .92rem; }
  .worker, .options, footer { display: flex; align-items: center; gap: .6rem; flex-wrap: wrap; }
  .worker span { flex: 1; }
  footer { justify-content: flex-end; }
  textarea {
    width: 100%;
    padding: .6rem;
    font: .9rem/1.5 monospace;
    background: var(--raised);
    color: var(--ink);
    border: 1px solid var(--edge);
    border-radius: var(--round);
  }
</style>
