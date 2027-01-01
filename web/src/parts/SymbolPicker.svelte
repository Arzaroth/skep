<script lang="ts">
  import { ask, reason } from "../lib/api.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { DEVICES, GLYPHS, deviceSymbol, type Identity } from "../lib/look.ts";
  import type { Machine } from "../lib/types.ts";
  import Device from "./Device.svelte";
  import Icon from "./Icon.svelte";

  let { machine, look }: { machine: Machine; look: Identity } = $props();
  const choice = $derived(deviceSymbol(machine, look.glyph));
  const other = Object.keys(GLYPHS).filter(key => !Object.hasOwn(DEVICES, key));
  const title = (key: string) => DEVICES[key] ?? key[0]!.toUpperCase() + key.slice(1);
  let saving = $state(false);
  let failure = $state("");
  let saved = $state.raw<Machine>();
  const error = $derived(failure || (hub.lost && saved === machine ? "Saved. The hub could not refresh the list." : ""));

  async function choose(after: string) {
    if (saving || after === choice.manual) return;
    saving = true;
    failure = "";
    saved = undefined;
    try {
      await ask("/api/symbol", { machine: machine.name, before: choice.manual, after }, { "X-Skep-Action": "symbol" });
      saved = machine;
    } catch (problem) {
      failure = reason(problem);
    } finally {
      await hub.refresh();
      saving = false;
    }
  }
</script>

<details class="symbols tint-{look.tint}">
  <summary>
    <Icon name="next" />
    <strong>Symbol</strong>
    <span>{choice.manual ? title(choice.manual) : `Automatic · ${title(choice.glyph)}`}</span>
    {#if !choice.detected}<small>Device unknown</small>
    {:else if choice.manual}<small>Detected {title(choice.detected)}</small>{/if}
  </summary>
  <div class="devices" role="group" aria-label="Device illustration">
    {#each ["", ...Object.keys(DEVICES)] as key}
      <button aria-pressed={choice.manual === key} aria-disabled={saving} onclick={() => choose(key)}>
        <Device glyph={key || choice.detected || look.glyph} tint={look.tint} />
        {key ? title(key) : "Automatic"}
      </button>
    {/each}
  </div>
  <div class="marks" role="group" aria-label="Other symbols">
    {#each other as key}
      <button aria-label={title(key)} title={title(key)} aria-pressed={choice.manual === key} aria-disabled={saving} onclick={() => choose(key)}>
        <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={GLYPHS[key]?.path} /></svg>
      </button>
    {/each}
  </div>
  <p role="status" class={{ error }}>{error || (saving ? "Saving…" : "The symbol is shared across browsers. Colour, role and group stay in this browser.")}</p>
</details>

<style>
  .symbols { container-type: inline-size; margin-bottom: 1rem; max-width: 100%; color: var(--soft); font-size: .92rem; white-space: normal; }
  summary { display: flex; flex-wrap: wrap; align-items: center; gap: .45rem .8rem; cursor: pointer; padding: .6rem 0; }
  summary::-webkit-details-marker { display: none; }
  summary strong { color: var(--ink); }
  summary span { color: var(--tint); font-weight: 600; }
  summary small { margin-left: auto; }
  details[open] summary :global(.icon) { transform: rotate(90deg); }
  .devices { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: .45rem; }
  @container (width >= 39rem) { .devices { grid-template-columns: repeat(5, minmax(0, 1fr)); } }
  @container (width >= 78rem) { .devices { grid-template-columns: repeat(10, minmax(0, 1fr)); } }
  button[aria-disabled=true] { cursor: progress; }
  button { color: var(--soft); padding: .5rem .3rem; background: var(--panel); font-size: .86rem; }
  button:enabled:hover { background: var(--raised); color: var(--ink); border-color: var(--line); }
  button[aria-pressed=true] { border-color: var(--honey); color: var(--honey-ink); background: var(--glint); }
  .devices button { display: flex; flex-direction: column; align-items: center; gap: .3rem; }
  .marks { display: flex; flex-wrap: wrap; gap: .32rem; margin-block: .8rem; }
  .marks button { display: grid; place-items: center; width: 2.45rem; height: 2.45rem; }
  .marks .icon { width: 1.3rem; height: 1.3rem; }
  p { font-size: .88rem; margin: 0; }
</style>
