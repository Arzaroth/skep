<script lang="ts">
  import { router } from "../lib/router.svelte.ts";
  import { finder, phrases } from "../lib/search.svelte.ts";
  import Icon from "./Icon.svelte";

  let field = $state<HTMLInputElement>();
  function shortcut(event: KeyboardEvent) {
    if (event.key !== "/" || event.defaultPrevented || event.ctrlKey || event.metaKey || event.altKey || event.isComposing) return;
    if (event.target instanceof HTMLElement && (event.target.isContentEditable || event.target.closest("input, textarea, select, dialog"))) return;
    event.preventDefault();
    field?.focus();
  }

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!phrases(finder.text).length) return;
    router.open("/search");
    finder.find();
  }
</script>

<svelte:window onkeydown={shortcut} />

<form class="find" role="search" onsubmit={submit}>
  <Icon name="search" />
  <input bind:this={field} aria-keyshortcuts="/" title="Search ( / )" type="search" aria-label="What was said to an agent" placeholder="Search conversations" bind:value={finder.text} />
  {#if !finder.text}<kbd>/</kbd>{/if}
</form>

<style>
  kbd {
    position: absolute;
    top: 50%;
    transform: translateY(-50%);
    right: .6rem;
    color: var(--soft);
    border: 1px solid var(--line);
    border-radius: .25rem;
    padding-inline: .33rem;
    font: .8rem/1.35 "Red Hat Text", sans-serif;
    pointer-events: none;
  }
  .find { container-type: inline-size; }
  .find:focus-within kbd { display: none; }
  @container (width < 15rem) { kbd { display: none; } }
</style>
