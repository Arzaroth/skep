<script lang="ts">
  import { size } from "../lib/comb.ts";
  import type { Point, Report } from "../lib/types.ts";
  import Fact from "./Fact.svelte";

  let { report, peak }: { report: Report; peak: Point | null } = $props();

  const percent = (value: number) => `${Math.round(value * 100)}%`;
  const high = (key: keyof Point) => peak && `up to ${percent(peak[key])} in the last hour`;
</script>

<dl class="facts">
  <Fact
    name="RAM" tint="ram"
    value="{size(report.ram_free)} free"
    share={1 - report.ram_free / report.ram_total}
    note={high("ram")}
    isLow={report.ram_free < report.ram_kept}
  />
  <Fact
    name="Processor" tint="processor"
    value="{percent(report.processor)} of {report.threads} threads"
    share={report.processor}
    note={high("processor")}
  />
  {#each report.cards as card}
    <Fact
      tint="vram"
      name={card.name.replace(/^NVIDIA (GeForce )?/, "")}
      value="{size(card.free)} free of {size(card.total)}"
      share={1 - card.free / card.total}
      note={report.cards.length === 1 ? high("vram") : null}
    />
  {/each}
  {#each report.disks as disk (disk.folder)}
    {#if disk.error}
      <Fact name="Disk {disk.folder}" value="cannot be read" note={disk.error} />
    {:else}
      {const kept = $derived(disk.kept ?? report.disk_kept)}
      {const isLow = $derived(disk.free < kept)}
      <Fact
        name="Disk {disk.folder}"
        value="{size(disk.free)} free of {size(disk.total)}"
        share={1 - disk.free / disk.total}
        note={isLow ? `less than the ${size(kept)} to keep` : null}
        {isLow}
      />
    {/if}
  {/each}
</dl>
