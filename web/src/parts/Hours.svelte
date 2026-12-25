<script lang="ts">
  import { hub } from "../lib/hub.svelte.ts";
  import Choice from "./Choice.svelte";

  const RANGES = [[1, "Hour"], [24, "Day"], [168, "Week"], [720, "Month"]] as const;
</script>

<Choice label="Time shown" options={RANGES} bind:value={hub.hours} />
