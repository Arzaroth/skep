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
  <input bind:this={field} aria-keyshortcuts="/" title="Search ( / )" type="search" aria-label="What was said to an agent" placeholder="Search what agents were told" bind:value={finder.text} />
</form>
