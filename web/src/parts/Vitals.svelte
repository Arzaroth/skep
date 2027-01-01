<script lang="ts">
  import type { Report } from "../lib/types.ts";

  let { report }: { report: Report } = $props();
  const reading = $derived(report.vitals);
</script>

{#if reading || report.report_ms != null}
  <div class="vitals">
    <span>Network <b>{reading?.connection ?? "Unknown"}</b></span>
    {#if report.report_ms != null}<span>Previous report <b>{report.report_ms} ms</b></span>{/if}
    <span>CPU <b>{reading?.cpu_c == null ? "temperature unknown" : reading.cpu_c + " °C"}</b></span>
    {#if report.cards.length}<span>GPU <b>{reading?.gpu_c == null ? "temperature unknown" : reading.gpu_c + " °C"}</b></span>{/if}
    <span>T3 <b>{reading?.t3 ? `${reading.t3.running} running, ${reading.t3.waiting} waiting` : "unavailable"}</b></span>
  </div>
{/if}

<style>
  .vitals { display: flex; flex-wrap: wrap; gap: .7rem 2rem; font-size: .9rem; color: var(--soft); margin: .25rem 0 1.25rem; padding-block: .85rem; border-block: 1px solid var(--edge); }
  b { display: block; color: var(--ink); font-size: 1rem; }
</style>
