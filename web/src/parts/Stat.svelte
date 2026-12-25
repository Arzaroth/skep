<script lang="ts">
  import type { Snippet } from "svelte";

  import Icon, { type IconName } from "./Icon.svelte";

  interface Props {
    label: string;
    value: string;
    of?: string;
    note: string;
    icon?: IconName;
    href?: string;
    isBad?: boolean;
    children?: Snippet;
  }
  let { label, value, of = "", note, icon, href, isBad = false, children }: Props = $props();
</script>

<svelte:element this={href ? "a" : "div"} {href} class={["stat", { bad: isBad }]}>
  <span class="label">{#if icon}<Icon name={icon} />{/if}{label}</span>
  <span class="value"><b>{value}</b>{#if of}<small>{of}</small>{/if}</span>
  {#if children}<span class="viz">{@render children()}</span>{/if}
  <span class="note">{note}</span>
</svelte:element>
