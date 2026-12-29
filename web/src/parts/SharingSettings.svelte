<script lang="ts">
  import { ask, reason } from "../lib/api.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine, Sharing } from "../lib/types.ts";

  let { machine }: { machine: Machine } = $props();
  let dialog: HTMLDialogElement;
  let before = $state.raw<Sharing>();
  let disabled = $state(false);
  let mode = $state<"all" | "list" | "none">("all");
  let list = $state("");
  let pending = $state(false);
  let problem = $state("");
  const projects = $derived([...new Set(list.split("\n").map(line => line.trim()).filter(Boolean))]);

  function open() {
    if (!machine.sharing) return;
    before = machine.sharing;
    disabled = before.disabled;
    mode = before.projects === null ? "all" : before.projects.length ? "list" : "none";
    list = before.projects?.join("\n") ?? "";
    problem = "";
    dialog.showModal();
  }

  async function save() {
    if (pending || !before || (!disabled && mode === "list" && !projects.length)) return;
    const after = { disabled, projects: disabled ? before.projects : mode === "all" ? null : mode === "none" ? [] : projects };
    pending = true;
    problem = "";
    try {
      await ask("/api/sharing", { machine: machine.name, before, after }, { "X-Skep-Action": "sharing" });
      await hub.refresh();
      dialog.close();
    } catch (error) {
      problem = reason(error);
    } finally {
      pending = false;
    }
  }
</script>

<button onclick={open} aria-label={"Settings for " + machine.name}>Settings</button>
<dialog bind:this={dialog} aria-label={"Job sharing for " + machine.name} oncancel={(event) => { if (pending) event.preventDefault(); }}>
  <form onsubmit={(e) => { e.preventDefault(); void save(); }}>
    <h2>Job sharing · {machine.name}</h2>
    <label><input type="checkbox" bind:checked={disabled} disabled={pending} /> Disable job sharing</label>
    {#if disabled}
      <p>This machine can’t send or receive new jobs. Reports, local jobs and work already accepted continue. The hub remembers this setting until you change it.</p>
    {:else}
      <fieldset disabled={pending}>
        <legend>Incoming jobs</legend>
        <label><input type="radio" value="all" bind:group={mode} /> All projects allowed by this machine</label>
        <label><input type="radio" value="none" bind:group={mode} /> None (send jobs only)</label>
        <label><input type="radio" value="list" bind:group={mode} /> Only these projects</label>
        {#if mode === "list"}
          <label class="list">One Git origin per line. Use a final * for a prefix.
            <textarea rows="4" required bind:value={list} placeholder="github.com/owner/*" spellcheck="false"></textarea>
          </label>
        {/if}
      </fieldset>
      {#if machine.report && !machine.report.error}
        <p>Last reported local permissions · <b>{machine.allowed?.join(", ") || "No projects"}</b></p>
      {/if}
      <p>The hub can only narrow the projects allowed by <code>[jobs].projects</code> on this machine. A paused worker stays paused.</p>
    {/if}
    {#if problem}<p class="error" role="alert">{problem}</p>{/if}
    <footer>
      <button type="button" disabled={pending} onclick={() => dialog.close()}>Cancel</button>
      <button class="apply" type="submit" disabled={pending || (!disabled && mode === "list" && !projects.length)}>{pending ? "Saving…" : "Save"}</button>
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
    width: min(30rem, 94vw);
    padding: clamp(1rem, 4vw, 1.6rem);
    overflow-wrap: anywhere;
    white-space: normal;
    text-align: left;
  }
  dialog::backdrop { background: rgb(0 0 0 / 40%); }
  form, fieldset, .list { display: grid; gap: .8rem; }
  fieldset { border: none; padding: 0; min-width: 0; }
  legend { margin-bottom: .6rem; font-weight: 600; }
  p:not(.error), .list { color: var(--soft); font-size: .92rem; }
  textarea {
    padding: .6rem;
    width: 100%;
    font: .9rem/1.5 monospace;
    background: var(--raised);
    color: var(--ink);
    border: 1px solid var(--edge);
    border-radius: var(--round);
  }
  footer { display: flex; justify-content: flex-end; gap: .65rem; }
</style>
