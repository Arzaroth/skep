<script lang="ts">
  import { short } from "../lib/comb.ts";
  import type { Alert } from "../lib/types.ts";
  import Ago from "./Ago.svelte";

  let { alerts }: { alerts: Alert[] } = $props();
</script>

<section class="block">
  <div class="over"><h2>Needs a look</h2>{#if alerts.length}<b>{alerts.length}</b>{/if}</div>
  {#if alerts.length}
    <ul class="alerts">
      {#each alerts as alert}
        <li class={{ urgent: alert.is_urgent }}>
          <strong>{alert.title}</strong>
          <Ago at={alert.since} />
          <span>{short(alert.detail)}</span>
        </li>
      {/each}
    </ul>
  {:else}
    <p class="none">Nothing needs you.</p>
  {/if}
</section>
