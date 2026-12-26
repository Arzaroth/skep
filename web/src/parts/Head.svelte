<script lang="ts">
  import type { Snippet } from "svelte";

  import Badge from "./Badge.svelte";

  let { title, badge, says, children }: { title: string; badge?: string; says?: Snippet; children?: Snippet } = $props();
</script>

<header class="head">
  <div>
    <h1>{#if badge}<Badge name={badge} size="large" />{/if}{title}</h1>
    {#if children}<div class="picks">{@render children()}</div>{/if}
  </div>
  {#if says}<p class="says">{@render says()}</p>{/if}
</header>
