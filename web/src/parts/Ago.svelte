<script lang="ts">
  import { span } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";

  let { at }: { at: number } = $props();
</script>

<time datetime={new Date(at * 1000).toISOString()}>{span(hub.now - at)} ago</time>
