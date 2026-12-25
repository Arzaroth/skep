<script lang="ts">
  import { count } from "../lib/fleet.ts";
  import { problems, readings } from "../lib/tools.ts";
  import type { Kiln, Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";
  import Stat from "../parts/Stat.svelte";

  let { machines }: { machines: Machine[] } = $props();

  const all = $derived(readings(machines, "Kiln"));
  const kilns = $derived(all.flatMap(({ name, value, read_at }) => (value ? [{ name, value, read_at }] : [])));
  const models = $derived(kilns.flatMap(({ value }) => value.models));
  const services = $derived(kilns.flatMap(({ value }) => Object.values(value.services)));

  const isDown = ({ running, health }: Kiln["services"][string]) => running === false || health === "unhealthy";
  const down = $derived(services.filter(isDown).length);
</script>

<Head title="Models" />

{#if kilns.length}
  <div class="strip">
    <Stat label="Loaded" value={String(models.filter(({ loaded }) => loaded).length)} note="in GPU memory" />
    <Stat label="Installed" value={String(models.length)} note="on {count(kilns.length, 'machine')}" />
    <Stat label="Services" value={String(services.length - down)} of="/ {services.length}" note="up" isBad={down > 0} />
  </div>
{/if}

{#each kilns as { name, value, read_at } (name)}
  <section class="block">
    <div class="over"><h2><Name {name} /></h2><span class="none">read <Ago at={read_at} /></span></div>
    <div class="pair flush">
      <table>
        <tbody>
          {#each value.models.toSorted((a, b) => Number(b.loaded) - Number(a.loaded)) as { id, loaded } (id)}
            <tr>
              <td><strong>{id}</strong></td>
              <td class="number"><span class="dot {loaded ? 'good' : 'absent'}">{loaded ? "loaded" : "installed"}</span></td>
            </tr>
          {:else}
            <tr><td>No model is installed.</td></tr>
          {/each}
        </tbody>
      </table>
      <table>
        <tbody>
          {#each Object.entries(value.services) as [service, state] (service)}
            <tr>
              <td>{service}</td>
              <td class="number"><span class="dot {isDown(state) ? 'bad' : 'good'}">{isDown(state) ? "down" : "up"}</span></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </section>
{/each}
{#if all.length === 0}<p class="none">No machine has read Kiln yet.</p>{/if}
<div class="block">{#each problems("Kiln", all) as text}<p class="none">{text}</p>{/each}</div>
