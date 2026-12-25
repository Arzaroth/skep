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
  {#if share !== null}
    <svg
      class={["meter", { low: isLow }]}
      role="meter"
      aria-label={name}
      aria-valuemin="0"
      aria-valuemax="100"
      aria-valuenow={Math.round(share * 100)}
    >
      <rect width="{Math.min(1, Math.max(0, share)) * 100}%" height="100%" />
    </svg>
  {/if}
</div>
