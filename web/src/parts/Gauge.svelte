<script lang="ts">
  import { percent } from "../lib/fleet.ts";
  import Meter from "./Meter.svelte";

  interface Props {
    name: string;
    share: number;
    peak?: number | null;
    text?: string;
    note?: string;
    isLow?: boolean;
    tint: string;
  }
  let { name, share, peak = null, text, note, isLow = false, tint }: Props = $props();
</script>

<div class="gauge">
  <b>{text ?? percent(share)}</b>
  <small>{note ?? (peak === null ? "" : `peak ${percent(peak)}`)}</small>
  <Meter {name} {share} {peak} {isLow} {tint} />
</div>
