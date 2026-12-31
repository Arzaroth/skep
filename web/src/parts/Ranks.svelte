<script lang="ts">
  import Provider from "../parts/Provider.svelte";
  import type { Part } from "../lib/usage.ts";
  import Meter from "./Meter.svelte";
  import Name from "./Name.svelte";

  interface Props {
    title: string;
    when: string;
    parts: Part[];
    look?: (name: string) => string;
    isMachines?: boolean;
    of: "tokens" | "usd";
    show: (value: number) => string;
  }
  let { title, when, parts, look = () => "", isMachines = false, of, show }: Props = $props();

  const FEW = 8;

  let isAll = $state(false);

  const rows = $derived(parts.filter((part) => part[of] > 0).toSorted((a, b) => b[of] - a[of]));
  const whole = $derived(rows.reduce((sum, part) => sum + part[of], 0));
  const percent = (value: number) => (value / whole < 0.01 ? "<1%" : `${Math.round((value / whole) * 100)}%`);
</script>

<section class="ranks">
  <div class="over"><h2>{title}</h2><span class="none">{when}</span></div>
  {#each isAll ? rows : rows.slice(0, FEW) as part (part.name)}
    <div class="rank">
      <span>{#if isMachines}<Name name={part.name} />{:else}<Provider name={part.name} />{part.name}{/if}</span>
      <span class="share"><b>{show(part[of])}</b> {percent(part[of])}</span>
      <Meter name="{part.name}, share of {title.toLowerCase()}" share={part[of] / whole} tint={look(part.name)} />
    </div>
  {:else}
    <p class="none">Nothing was used.</p>
  {/each}
  {#if rows.length > FEW}
    <button class="more" onclick={() => (isAll = !isAll)}>{isAll ? "Show fewer" : `Show all ${rows.length}`}</button>
  {/if}
</section>
