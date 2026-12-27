<script lang="ts">
  import { ask, reason } from "../lib/api.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { reachableHub, setupCommand, type Invitation, type Platform } from "../lib/setup.ts";
  import Choice from "./Choice.svelte";

  const reachable = reachableHub(location.origin);
  let dialog: HTMLDialogElement;
  let field = $state<HTMLTextAreaElement>();
  let name = $state("");
  let platform = $state<Platform>("linux");
  let reports = $state(true);
  let actions = $state(false);
  let cleanup = $state(false);
  let packages = $state(false);
  let pending = $state(false);
  let problem = $state("");
  let copied = $state(false);
  let invitation = $state<Invitation | null>(null);
  const known = $derived(hub.state?.machines.find((m) => m.name === name));
  const command = $derived(invitation ? setupCommand(location.origin, invitation.code, platform, reports, actions, cleanup, packages) : "");
  const seconds = $derived(Math.max(0, Math.ceil((invitation?.until ?? 0) - hub.now)));

  async function invite() {
    if (pending || known) return;
    problem = "";
    copied = false;
    pending = true;
    try {
      invitation = await ask<Invitation>("/api/invite", { name, only_reports: reports }, { "X-Skep-Action": "invite" });
    } catch (error) {
      problem = reason(error);
    } finally {
      pending = false;
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(command);
      copied = true;
    } catch {
      field?.focus();
      field?.select();
      problem = "Command selected. Use your device’s Copy command.";
    }
  }

  function reset() {
    invitation = null;
    name = problem = "";
    actions = cleanup = packages = copied = false;
    reports = true;
  }
</script>

<button class="apply" onclick={() => dialog.showModal()}>Add machine</button>
<dialog bind:this={dialog} aria-labelledby="add-title" onclose={reset} oncancel={(event) => { if (pending) event.preventDefault(); }}>
  <h2 id="add-title">Add machine</h2>
  {#if !reachable || location.protocol !== "https:"}
    {#if !reachable}
      <p>This address points to the current machine. Open the dashboard using an HTTPS address the new machine can reach.</p>
    {:else}
      <p>Open this dashboard over HTTPS for automatic setup. On a trusted private network, you can also pair manually.</p>
    {/if}
    <p>On the hub, replace <b>tower</b> with your machine name. Omit <code>--only-reports</code> for a trusted machine.</p>
    <code>skep hub add tower --only-reports</code>
    <p>On the new machine, join with the printed token and keep the agent running.</p>
    <code>skep join '{reachable ? location.origin : "https://your-hub.example"}'<br />skep agent</code>
    <footer><button onclick={() => dialog.close()}>Close</button></footer>
  {:else if !invitation}
    <form onsubmit={(e) => { e.preventDefault(); void invite(); }}>
      <fieldset disabled={pending}>
        <label class="name">Machine name
          <input required maxlength="64" pattern="[a-zA-Z0-9_.\-]+" placeholder="e.g. tower" bind:value={name} />
        </label>
        {#if known}<p class="error">This name is already in use.</p>{/if}
        <div class="line">System
          <Choice label="System" options={[["linux", "Linux"], ["mac", "macOS"]] as const} bind:value={platform} />
        </div>
        <small>{platform === "mac" ? "Apple silicon with a signed-in desktop session." : "x86_64 or ARM64 with a systemd user session."}</small>
        <div class="line">Access
          <Choice label="Access" options={[["report", "Report only"], ["trusted", "Trusted"]] as const}
            bind:value={() => reports ? "report" : "trusted", (value) => (reports = value === "report")} />
        </div>
        <small>{reports ? "Sends reports and agent setup. Cannot read other machines or run fleet jobs." :
          "Can read the fleet and exchange jobs under local rules. Use only on machines you control."}</small>
        <div class="permissions">
          {#if reports}
            <label><input type="checkbox" bind:checked={packages} /> Share installed packages</label>
          {:else}
            <label><input type="checkbox" bind:checked={actions} /> Allow remote actions</label>
            {#if actions}<label><input type="checkbox" bind:checked={cleanup} /> Allow permanent storage cleanup</label>{/if}
          {/if}
          <small>Confirm permissions on the new machine. Existing settings stay in place.</small>
        </div>
      </fieldset>
      <footer>
        <button type="button" disabled={pending} onclick={() => dialog.close()}>Cancel</button>
        <button type="submit" class="apply" disabled={pending || !name || !!known}>{pending ? "Creating…" : "Create command"}</button>
      </footer>
    </form>
  {:else}
    <div class="line"><strong>{name}</strong> <span>{platform === "mac" ? "macOS" : "Linux"} · {reports ? "Report only" : "Trusted"}</span></div>
    {#if known?.report}
      <p class="good" role="status">First report received from {name}.</p>
      {#if known.report.error}<p class="error">{known.report.error}</p>{/if}
    {:else if known}
      <p class="working" role="status">Paired. Waiting for the first report…</p>
    {:else if !seconds}
      <p role="status">This setup command expired.</p>
    {:else if command}
      <p>Run this once in a terminal on <b>{name}</b> as the user who will run Skep. It installs the agent and starts it at sign-in.</p>
      <textarea bind:this={field} readonly aria-label="Setup command" value={command} spellcheck="false" onclick={() => field?.select()}></textarea>
      <small>Keep this command private. The code expires in {Math.floor(seconds / 60)}:{String(seconds % 60).padStart(2, "0")}.</small>
      <p class="working" role="status">Waiting for {name}…</p>
    {:else}
      <p class="error">Could not build a setup command for this address.</p>
    {/if}
    <footer>
      <button disabled={pending} onclick={() => dialog.close()}>{known?.report ? "Done" : "Close"}</button>
      {#if !known && seconds && command}
        <button class="apply" onclick={copy}>{copied ? "Copied" : "Copy command"}</button>
      {:else if !known}
        <button class="apply" disabled={pending} onclick={invite}>Create new command</button>
      {/if}
    </footer>
  {/if}
  {#if problem}<p class="error" role="alert">{problem}</p>{/if}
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
  }
  dialog::backdrop { background: rgb(0 0 0 / 40%); }
  dialog[open], form, fieldset { display: grid; gap: .9rem; }
  fieldset { border: none; padding: 0; min-width: 0; }
  .name { display: grid; gap: .4rem; }
  input:not([type="checkbox"]), textarea { width: 100%; padding: .5rem; }
  .line, footer, .permissions label { display: flex; align-items: center; gap: .65rem; flex-wrap: wrap; }
  .line { justify-content: space-between; }
  small { font-size: .92rem; color: var(--soft); }
  .line + small { margin-top: -.6rem; }
  .permissions { display: grid; gap: .6rem; border-top: 1px solid var(--edge); padding-top: 1rem; }
  textarea { font: .9rem/1.5 monospace; background: var(--raised); color: var(--ink); border: none; border-radius: var(--round); min-height: 9rem; }
  footer { justify-content: flex-end; }
</style>
