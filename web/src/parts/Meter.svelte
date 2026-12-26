<script lang="ts">
  interface Props {
    name: string;
    share: number;
    mark?: number | null;
    isLow?: boolean;
    tint?: string;
  }
  let { name, share, mark = null, isLow = false, tint = "" }: Props = $props();

  const within = (value: number) => Math.min(1, Math.max(0, value || 0)) * 100;
</script>

<svg
  class={["meter", tint, { low: isLow }]}
  role="meter"
  aria-label={name}
  aria-valuemin="0"
  aria-valuemax="100"
  aria-valuenow={Math.round(within(share))}
>
  <rect class="track" y="3" width="100%" height="6" rx="1.5" />
  <rect class="fill" y="3" width="{within(share)}%" height="6" rx="1.5" />
  {#if mark !== null}<rect class="mark" x="{within(mark) * 0.995}%" width="2" height="12" />{/if}
</svg>
