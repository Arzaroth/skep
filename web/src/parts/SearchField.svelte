<script lang="ts">
  import { router } from "../lib/router.svelte.ts";
  import { finder, phrases } from "../lib/search.svelte.ts";
  import Icon from "./Icon.svelte";

  function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!phrases(finder.text).length) return;
    router.open("/search");
    finder.find();
  }
</script>

<form class="find" role="search" onsubmit={submit}>
  <Icon name="search" />
  <input type="search" aria-label="What was said to an agent" placeholder="Search what agents were told" bind:value={finder.text} />
</form>
