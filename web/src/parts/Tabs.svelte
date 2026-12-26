<script lang="ts">
  import { hub } from "../lib/hub.svelte.ts";
  import { machinePath, pagePath, PAGES, sectionOf } from "../lib/route.ts";
  import { router } from "../lib/router.svelte.ts";
  import Badge from "./Badge.svelte";

  const section = $derived(sectionOf(router.route.view));
  const machines = $derived(section?.pages[0] === "machines" ? (hub.state?.machines ?? []) : []);
  const tabs = $derived([
    ...(section?.pages ?? []).map((page) => ({ path: pagePath(page), text: page === "machines" ? "All" : PAGES[page], badge: "" })),
    ...machines.map(({ name }) => ({ path: machinePath(name), text: name, badge: name })),
  ]);
  const path = $derived(
    router.route.view === "machine" ? machinePath(router.route.name)
    : router.route.view === "nowhere" ? "" : pagePath(router.route.view),
  );

  let list = $state<HTMLElement>();
  $effect(() => {
    void [path, tabs.length];
    list?.querySelector('[aria-current="page"]')?.scrollIntoView({ block: "nearest", inline: "nearest" });
  });
</script>

{#if tabs.length > 1}
  <nav class="tabs" aria-label={section?.name} bind:this={list}>
    {#each tabs as tab (tab.path)}
      <a href={tab.path} aria-current={tab.path === path ? "page" : undefined}>
        {#if tab.badge}<Badge name={tab.badge} />{/if}{tab.text}
      </a>
    {/each}
  </nav>
{/if}
