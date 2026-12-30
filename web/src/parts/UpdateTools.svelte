<script lang="ts">
  import { updateMany, type Update } from "../lib/actions.svelte.ts";
  import { count } from "../lib/fleet.ts";
  import Badge from "./Badge.svelte";

  let { groups, single = false, fleet = false, excluded = 0, disabled = false }: {
    groups: Update[][]; single?: boolean; fleet?: boolean; excluded?: number; disabled?: boolean;
  } = $props();
  let dialog: HTMLDialogElement;
  let plan = $state.raw<Update[][]>([]);
  const title = $derived(fleet ? "Update all" : single ? "Update " + groups[0]?.[0]?.tool : "Update machine");
  const targets = $derived(plan.flat());
  const dotfiles = $derived(targets[0]?.tool === "Dotfiles");
  const includes = (tool: string) => targets.some((one) => one.tool === tool);
  const changed = $derived(disabled || JSON.stringify(plan) !== JSON.stringify(groups));

  function review() {
    plan = groups;
    dialog.showModal();
  }
</script>

<button class={{ apply: fleet, single }} disabled={disabled || !groups.length}
  aria-label={fleet ? title : title + " " + groups[0]?.[0]?.machine} onclick={review}>{single ? "Update" : title}</button>

<dialog bind:this={dialog} onclose={() => plan = []} aria-label={title}>
  {#if plan.length}
    <h2>{fleet ? "Update all machines" : "Update " + targets[0]?.machine}</h2>
    {#if dotfiles}
      <p>Fetch each machine’s upstream and fast-forward <code>~/dotfiles</code> if possible. Local changes and diverged branches block the update.</p>
    {:else}
      <p>Install {count(targets.length, "upgrade")} on {count(plan.length, "machine")}. Each release is checked again before installation.</p>
    {/if}
    <div class="list">
      {#each plan as items}
        {const name = $derived(items[0]!.machine)}
        <div class="group">
          <strong><Badge {name} /> {name}</strong>
          <div>{items.map(({ tool, version, stamp, available }) => stamp
            ? stamp.replace(" ", " → ") + " · " + version.slice(0, 10)
            : tool + " " + version + " → " + available).join(" · ")}</div>
        </div>
      {/each}
    </div>
    {#if excluded}<p>{count(excluded, "machine")} excluded because updates are unavailable or busy.</p>{/if}
    <p>Keep this tab open. {#if !dotfiles && targets.length > 1}If a tool fails, the remaining updates on that machine stop.{/if}</p>
    {#if targets.some((one) => one.tool !== "skep" && one.tool !== "Dotfiles")}
      <p>Updaters outside Skep install their latest release. If it changes during installation, the result may differ from this list and that machine’s queue will stop.</p>
    {/if}
    {#if includes("Remuda")}<p>Remuda syncs its installed services and may restart them.</p>{/if}
    {#if includes("TokenGauge")}<p>TokenGauge refreshes installed frontends and may restart its daemon. Restart any remaining processes to load the new version.</p>{/if}
    {#if includes("TailGauge")}<p>TailGauge also refreshes installed frontends.</p>{/if}
    {#if includes("Veil")}<p class="warn">Veil will restart the desktop shell.</p>{/if}
    {#if includes("Kiln")}<p>Kiln also updates its installed widget.</p>{/if}
    {#if includes("skep")}<p>Running Skep agents and hubs keep their current version until restarted.</p>{/if}
    {#if changed}<p class="error" role="alert">Availability changed. Close and review the list again.</p>{/if}
    <footer>
      <button onclick={() => dialog.close()}>Back</button>
      <button class="apply" disabled={changed} onclick={() => { if (!changed && updateMany(plan)) dialog.close(); }}>{dotfiles ? "Update " + count(plan.length, "machine") : "Install " + count(targets.length, "upgrade")}</button>
    </footer>
  {/if}
</dialog>

<style>
  .single { display: block; padding: .2rem .45rem; margin-top: .2rem; font-size: .85rem; }
  dialog {
    margin: auto;
    border: 1px solid var(--edge);
    background: var(--ground);
    color: var(--ink);
    border-radius: var(--round);
    width: min(32rem, 94vw);
    padding: clamp(1rem, 4vw, 1.6rem);
    white-space: normal;
    text-align: left;
    overflow-wrap: anywhere;
    font-weight: normal;
  }
  dialog::backdrop { background: rgb(0 0 0 / 40%); }
  dialog[open] { display: grid; gap: .85rem; }
  .list { overflow: auto; max-height: 34dvh; }
  .group { padding-block: .6rem; border-top: 1px solid var(--edge); color: var(--soft); }
  strong, footer { display: flex; align-items: center; gap: .5rem; color: var(--ink); }
  strong { margin-bottom: .35rem; }
  footer { justify-content: flex-end; flex-wrap: wrap; }
</style>
