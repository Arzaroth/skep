<script lang="ts">
  import { hub } from "../lib/hub.svelte.ts";
  import { machinePath } from "../lib/route.ts";
  import Badge from "./Badge.svelte";

  let { name }: { name: string } = $props();

  const isKnown = $derived(hub.looks.has(name));
</script>

{#if isKnown}
  <a class={["who", `tint-${hub.looks.get(name)?.tint ?? 1}`]} href={machinePath(name)}><Badge {name} />{name}</a>
{:else}
  <span class="who">{name}</span>
{/if}
