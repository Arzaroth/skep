<script lang="ts">
  interface Props {
    name: string;
    share: number;
    peak?: number | null;
    isLow?: boolean;
    tint?: string;
    isThick?: boolean;
  }
  let { name, share, peak = null, isLow = false, tint = "", isThick = false }: Props = $props();

  const within = (value: number) => Math.min(1, Math.max(0, value || 0)) * 100;
</script>

<svg
  class={["meter", tint, { low: isLow, thick: isThick }]}
  role="meter"
  aria-label={name}
  aria-valuemin="0"
  aria-valuemax="100"
  aria-valuenow={Math.round(within(share))}
>
  <rect class="fill" width="{within(share)}%" height="100%" />
  {#if isThick}
    {#each [25, 50, 75] as part}<rect class="quarter" x="{part}%" width="1" height="100%" />{/each}
  {/if}
  {#if peak !== null}<rect class="peak" x="{within(peak) * 0.99}%" width="2" height="100%" />{/if}
</svg>
