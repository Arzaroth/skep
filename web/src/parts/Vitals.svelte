<script lang="ts">
  import type { Report } from "../lib/types.ts";

  let { report }: { report: Report } = $props();
  const reading = $derived(report.vitals);
</script>

{#if reading || report.report_ms != null}
  <div class="vitals">
    <span>{reading?.connection ?? "Network unknown"}</span>
    {#if report.report_ms != null}<span>Previous report {report.report_ms} ms</span>{/if}
    <span>CPU {reading?.cpu_c == null ? "temperature unknown" : reading.cpu_c + " °C"}</span>
    {#if report.cards.length}<span>GPU {reading?.gpu_c == null ? "temperature unknown" : reading.gpu_c + " °C"}</span>{/if}
    <span>T3 {reading?.t3 ? `${reading.t3.running} running, ${reading.t3.waiting} waiting` : "unavailable"}</span>
  </div>
{/if}

<style>
  .vitals { display: flex; flex-wrap: wrap; gap: .25rem 1rem; font-size: .93rem; color: var(--soft); margin-block: .45rem; }
</style>
