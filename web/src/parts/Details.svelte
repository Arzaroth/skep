<script lang="ts">
  import { onDestroy, type Snippet } from "svelte";
  let { label, description, tone = "", children }: {
    label: string; description: string; tone?: string; children: Snippet;
  } = $props();

  const id = $props.id();
  let trigger: HTMLButtonElement;
  let panel: HTMLDivElement;
  let open = $state(false);
  let timer: ReturnType<typeof setTimeout>;

  function show() {
    clearTimeout(timer);
    if (!panel.matches(":popover-open")) panel.showPopover();
    open = true;
    const box = trigger.getBoundingClientRect();
    const top = box.top - 12;
    const bottom = innerHeight - box.bottom - 12;
    const above = top >= panel.scrollHeight || top > bottom;
    panel.style.maxHeight = Math.max(40, above ? top : bottom) + "px";
    panel.style.top = Math.max(8, Math.min(innerHeight - panel.offsetHeight - 8,
      above ? box.top - panel.offsetHeight - 4 : box.bottom + 4)) + "px";
    panel.style.left = Math.max(8, Math.min(box.left, innerWidth - panel.offsetWidth - 8)) + "px";
  }

  function leave() {
    clearTimeout(timer);
    timer = setTimeout(() => {
      if (!panel.matches(":hover, :focus-within") && !trigger.matches(":hover, :focus")) panel.hidePopover();
    }, 180);
  }

  onDestroy(() => clearTimeout(timer));
</script>

<button class={tone} bind:this={trigger} aria-label={description} aria-expanded={open}
  aria-controls={id} aria-describedby={id} onfocus={(event) => { if (!(event.relatedTarget instanceof Node && panel.contains(event.relatedTarget))) show(); }} onblur={leave}
  onpointerenter={(event) => { if (event.pointerType === "mouse") show(); }}
  onpointerleave={leave} onclick={show}>{label}</button>
<div role="group" {id} bind:this={panel} popover="auto" ontoggle={() => open = panel.matches(":popover-open")}
  onpointerleave={leave} onfocusout={leave}>
  {@render children()}
</div>

<style>
  button {
    background: transparent;
    border: 0;
    padding: .25rem 0;
    font: inherit;
    color: var(--honey-ink);
    white-space: nowrap;
    text-decoration: underline dotted;
    text-underline-offset: .25em;
  }
  div {
    position: fixed;
    overflow: auto;
    inset: auto;
    margin: 0;
    width: min(20rem, 100vw - 1rem);
    padding: .85rem 1rem;
    color: var(--ink);
    background: var(--ground);
    border: 1px solid var(--edge);
    border-radius: var(--round);
    box-shadow: 0 .4rem 1.6rem #0002;
    font-size: .95rem;
    font-weight: normal;
    text-align: left;
    white-space: normal;
    overflow-wrap: anywhere;
  }
  div:popover-open { display: grid; gap: .45rem; }
</style>
