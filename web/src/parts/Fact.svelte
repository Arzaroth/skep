<script lang="ts">
  import Meter from "./Meter.svelte";

  interface Props {
    name: string;
    value: string;
    share?: number | null;
    note?: string | null;
    isLow?: boolean;
    title?: string;
  }
  let { name, value, share = null, note = null, isLow = false, title }: Props = $props();
</script>

<div {title}>
  <dt>{name}</dt>
  <dd>{value}</dd>
  {#if note}<dd class="note">{note}</dd>{/if}
  {#if share !== null}<Meter {name} {share} {isLow} />{/if}
</div>
