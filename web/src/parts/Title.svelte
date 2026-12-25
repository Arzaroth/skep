<script lang="ts">
  import { size, span } from "../lib/comb.ts";
  import { hub } from "../lib/hub.svelte.ts";
  import { machinePath } from "../lib/route.ts";
  import type { Machine } from "../lib/types.ts";
  import Ago from "./Ago.svelte";

  let { machine, isLink = false }: { machine: Machine; isLink?: boolean } = $props();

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

<div class="title">
  {#if isLink}
    <h2><a href={machinePath(machine.name)}>{machine.name}</a></h2>
  {:else}
    <h1>{machine.name}</h1>
  {/if}
  {#if machine.report}<span class="seen"><Ago at={machine.seen} /></span>{/if}
  {#if reserved}<span class="reserved">{what} for {span(reserved.until - hub.now)}</span>{/if}
</div>
