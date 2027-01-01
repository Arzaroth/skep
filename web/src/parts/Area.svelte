<script lang="ts">
  import { trace } from "../lib/chart.ts";

  let { values, look = "" }: { values: (number | null)[]; look?: string } = $props();
  const id = $props.id();
</script>

<g class={look}>
  <defs>
    <linearGradient {id} x2="0" y2="1">
      <stop stop-color="var(--tint)" stop-opacity=".3" />
      <stop offset="1" stop-color="var(--tint)" stop-opacity=".015" />
    </linearGradient>
  </defs>
  <path d={trace(values, 1, true)} fill="url(#{id})" />
</g>
