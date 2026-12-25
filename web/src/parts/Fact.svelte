<script lang="ts">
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
  {#if share !== null}<meter class={{ low: isLow }} min="0" max="1" value={share} aria-label={name}></meter>{/if}
</div>
