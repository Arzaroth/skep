<script lang="ts">
  import { STATES, type State } from "../lib/fleet.ts";

  let { state }: { state: State } = $props();
</script>

<span class="dot {state}">{STATES[state]}</span>
