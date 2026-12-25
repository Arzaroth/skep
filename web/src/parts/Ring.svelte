<script lang="ts">
  let { share, name }: { share: number; name: string } = $props();

  const LENGTH = 100;
  const part = $derived(Math.min(1, Math.max(0, share)) * LENGTH);
</script>

<svg class="ring-meter" viewBox="0 0 40 40" role="img" aria-label="{name}: {Math.round(share * 100)}%">
  <circle cx="20" cy="20" r="16" pathLength={LENGTH} />
  <circle class="part" cx="20" cy="20" r="16" pathLength={LENGTH} stroke-dasharray="{part} {LENGTH}" />
</svg>
