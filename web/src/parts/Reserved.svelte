<script lang="ts">
  import { size, span } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import type { Machine } from "../lib/types.ts";

  let { machine }: { machine: Machine } = $props();

  const reserved = $derived(machine.report?.reserved);
  const what = $derived.by(() => {
    if (!reserved) return "";
    if (reserved.whole) return "Reserved";
    const amounts = [
      reserved.ram && `${size(reserved.ram)} of RAM`,
      reserved.vram && `${size(reserved.vram)} of GPU memory`,
      reserved.cpus && `${reserved.cpus} threads`,
    ];
    return `${amounts.filter(Boolean).join(", ")} reserved`;
  });
</script>

{#if reserved}<span class="reserved-for">{what} for {span(reserved.until - hub.now)}</span>{/if}
