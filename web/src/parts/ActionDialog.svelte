<script lang="ts">
  import { onDestroy } from "svelte";
  import { size } from "../lib/comb.ts";
  import { actions, canClean, enabled, type Request } from "../lib/actions.svelte.ts";
  import { Asking } from "../lib/asking.svelte.ts";
  import Badge from "./Badge.svelte";

  const labels = {
    reserve: "Reserve", release: "Release reservation", pause: "Pause worker", resume: "Resume worker",
    clean: "Delete permanently",
    cancel: "Cancel job", stop: "Stop job", load: "Load model", unload: "Unload model", sync: "Apply setting",
  };
  const action = $derived(actions.selected);
  const request = new Asking<boolean>();
  let dialog: HTMLDialogElement;
  let minutes = $state(60);
  let partial = $state(false);
  let ram = $state(0);
  let vram = $state(0);
  let cpus = $state(0);
  let choice = $state("");
  const folder = $derived(action?.kind === "clean"
    ? action.targets.length === 1 ? action.targets[0] : action.targets.find(({ path }) => path === choice)
    : undefined);
  const available = (target: Request) => target.kind === "clean" ? canClean(target.machine) : enabled(target.machine);
  let result = $state("");
  let problem = $state("");

  $effect(() => {
    if (action) dialog.showModal();
  });

  function reset() {
    request.forget();
    actions.selected = null;
    choice = result = problem = "";
    minutes = 60;
    partial = false;
    ram = vram = cpus = 0;
  }
  onDestroy(reset);

  async function send(target: Request) {
    if (request.isAsking || !available(target) || problem || result) return;
    if (target.kind === "clean" && !folder) return;
    const payload = target.kind === "reserve"
      ? { ...target, minutes, ...(partial && { ram, vram, cpus }) }
      : target.kind === "clean" ? { machine: target.machine, kind: "clean", path: folder!.path, stamp: folder!.stamp }
      : "pid" in target ? { machine: target.machine, kind: target.kind, pid: target.pid, started: target.started } : target;
    await request.send(payload, 500, true);
    if (action !== target) return;
    const reply = request.replies?.[target.machine];
    if (reply?.value === true) {
      result = target.kind === "clean" ? "Folder deleted. The next report will show the remaining space."
        : target.kind === "sync" || "model" in target
        ? "Change confirmed. The next reading can take a minute."
        : "Request accepted. The next machine report will show the result.";
    } else {
      problem = request.problem ?? reply?.error ?? "No confirmation received. Check the latest report before trying again.";
    }
  }
</script>

<dialog bind:this={dialog} onclose={reset} aria-labelledby="action-title">
  {#if action}
    {const target = $derived(action)}
    <form onsubmit={(e) => { e.preventDefault(); void send(target); }}>
      <span class="who"><Badge name={target.machine} />{target.machine}</span>
      <h2 id="action-title">{target.kind === "clean" ? target.what : labels[target.kind]}</h2>
      {#if result}
        <p role="status">{result}</p>
      {:else if problem}
        <p class="error" role="alert">{problem}</p>
      {:else if request.isAsking}
        <p role="status">Waiting for {target.machine}. Closing this window won’t cancel the request.</p>
      {:else if !available(target)}
        <p role="alert">This machine is no longer available.</p>
      {:else if target.kind === "clean"}
        {#if target.targets.length === 1 && folder}
          <p class="path"><b>{size(folder.size)}</b><br />{folder.path}</p>
        {:else}
          <fieldset>
            <legend>Choose one folder to delete</legend>
            {#each target.targets as item (item.path)}
              <label class="target">
                <input type="radio" name="folder" value={item.path} bind:group={choice} required />
                <span class="path"><b>{size(item.size)}</b><br />{item.path}</span>
              </label>
            {/each}
          </fieldset>
        {/if}
        <p>{target.what === "Merged worktree"
          ? "This deletes the entire worktree, including ignored files. The branch stays."
          : "This deletes the selected folder and its contents. The rest of the project stays."}
          You can’t undo this.</p>
      {:else if target.kind === "reserve"}
        <p>Running jobs continue. {target.reserved ? "This replaces the current reservation." : ""}</p>
        <label>Duration in minutes <input type="number" min="1" max="10080" required bind:value={minutes} /></label>
        <label><input type="checkbox" bind:checked={partial} /> Reserve part of the machine</label>
        {#if partial}
          <div class="amounts">
            <label>RAM (GiB)<input type="number" min="0" max="1048576" required bind:value={ram} /></label>
            <label>VRAM (GiB)<input type="number" min="0" max="1048576" required bind:value={vram} /></label>
            <label>Threads<input type="number" min="0" max="65536" required bind:value={cpus} /></label>
          </div>
          {#if !ram && !vram && !cpus}<p>Enter at least one amount.</p>{/if}
        {:else}
          <p>No new jobs can start during the reservation.</p>
        {/if}
      {:else if target.kind === "release"}
        <p>Return the reserved resources to the queue now.</p>
      {:else if target.kind === "pause"}
        <p>Stop accepting new remote jobs. Local jobs and work already accepted continue.</p>
      {:else if target.kind === "resume"}
        <p>Accept remote jobs again for the configured projects.</p>
      {:else if "pid" in target}
        <p><b>{target.program}</b> (PID {target.pid})</p>
        <p>{target.kind === "stop" ? "Stop the running job and its processes. Unsaved work may be lost." : "Remove the waiting job before it starts."}</p>
      {:else if "model" in target}
        <p>{target.model}</p>
        <p>{target.kind === "unload" ? "Ask Kiln to release the model’s memory. Active clients may be interrupted." : "Ask Kiln to load this model into memory."}</p>
      {:else if target.kind === "sync"}
        {const setting = $derived(target.setting)}
        <p>In {setting.agent}’s {setting.item}, change <b>{setting.part.name}</b> from <b>{setting.part.found}</b> to <b>{setting.part.wanted}</b> to match {setting.baseline}.</p>
      {/if}
      <footer>
        <button type="button" onclick={() => dialog.close()}>{result || problem || request.isAsking ? "Close" : "Back"}</button>
        {#if !result && !problem && !request.isAsking && available(target)}
          <button type="submit" class={["apply", { danger: target.kind === "clean" }]}
            disabled={target.kind === "clean" ? !folder : target.kind === "reserve" && partial && !ram && !vram && !cpus}>{labels[target.kind]}</button>
        {/if}
      </footer>
    </form>
  {/if}
</dialog>

<style>
  dialog {
    margin: auto;
    border: 1px solid var(--edge);
    background: var(--ground);
    color: var(--ink);
    border-radius: var(--round);
    width: min(27rem, 94vw);
    padding: clamp(1rem, 4vw, 1.6rem);
    overflow-wrap: anywhere;
  }
  dialog::backdrop { background: rgb(0 0 0 / 40%); }
  form { display: grid; gap: 1rem; }
  input[type="number"] { display: block; width: 100%; margin-top: 0.3rem; padding-inline: 0.45rem; }
  .amounts { display: grid; gap: 0.6rem; grid-template-columns: repeat(auto-fit, minmax(6.5rem, 1fr)); }
  fieldset { border: none; padding: 0; min-width: 0; max-height: 40dvh; overflow-y: auto; }
  .target { display: flex; align-items: center; gap: 0.6rem; padding: 0.6rem 0.3rem; cursor: pointer; }
  .target + .target { border-top: 1px solid var(--edge); }
  .target:hover, .target:has(:checked) { background: var(--raised); }
  .path { white-space: pre-wrap; }
  .apply.danger:enabled { background: var(--alarm); color: var(--ground); }
  .apply.danger:enabled:hover { background: color-mix(in srgb, var(--alarm) 86%, var(--ink)); }
  footer { display: flex; justify-content: flex-end; gap: 0.6rem; margin-top: 0.5rem; flex-wrap: wrap; }
</style>
