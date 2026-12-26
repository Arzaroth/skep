<script lang="ts">
  import { hub } from "../lib/hub.svelte.ts";
  import { pagePath, sectionOf, SECTIONS } from "../lib/route.ts";
  import { router } from "../lib/router.svelte.ts";
  import SearchField from "./SearchField.svelte";

  const here = $derived(sectionOf(router.route.view));
</script>

<header class="bar">
  <div>
    <a class="name" href="/"><img src="/icon.svg" alt="" width="28" height="28" />skep</a>
    <nav aria-label="Pages">
      {#each SECTIONS as section (section.name)}
        <a href={pagePath(section.pages[0])} aria-current={here === section ? "true" : undefined}>{section.name}</a>
      {/each}
    </nav>
    <SearchField />
    <button onclick={() => hub.logOut()}>Log out</button>
  </div>
</header>
