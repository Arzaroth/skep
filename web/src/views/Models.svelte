<script lang="ts">
  import { problems, readings } from "../lib/tools.ts";
  import type { Kiln, Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";

  let { machines }: { machines: Machine[] } = $props();

  const kilns = $derived(readings(machines, "Kiln").filter(({ value, error }) => value || error));

  const broken = (kiln: Kiln) =>
    Object.entries(kiln.services)
      .filter(([, service]) => service.running === false || service.health === "unhealthy")
      .map(([name]) => name);
</script>

<section class="tools">
  <h1>Models</h1>
  {#if kilns.length === 0}<p class="none">No machine has Kiln.</p>{/if}
  <div class="quotas">
    {#each kilns as { name, value, read_at } (name)}
      {#if value}
        {const loaded = $derived(value.models.filter((model) => model.loaded))}
        {const idle = $derived(value.models.length - loaded.length)}
        <article>
          <h2>{name}</h2>
          {#if loaded.length}
            <ul>{#each loaded as model (model.id)}<li class="loaded">{model.id}</li>{/each}</ul>
          {:else}
            <p>No model is loaded.</p>
          {/if}
          <p>{idle} {idle === 1 ? "other is" : "others are"} installed</p>
          {#each broken(value) as service (service)}<p class="error">{service} is down</p>{/each}
          <p class="none">Read <Ago at={read_at} /></p>
        </article>
      {/if}
    {/each}
  </div>
  {#each problems("Kiln", kilns) as text}<p class="none">{text}</p>{/each}
</section>
