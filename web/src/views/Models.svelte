<script lang="ts">
  import ActionButton from "../parts/ActionButton.svelte";
  import { enabled } from "../lib/actions.svelte.ts";
  import { count } from "../lib/fleet.ts";
  import { problems, readings } from "../lib/tools.ts";
  import type { Kiln, Machine } from "../lib/types.ts";
  import Ago from "../parts/Ago.svelte";
  import Head from "../parts/Head.svelte";
  import Name from "../parts/Name.svelte";

  let { machines }: { machines: Machine[] } = $props();

  const all = $derived(readings(machines, "Kiln"));
  const kilns = $derived(all.flatMap(({ name, value, read_at }) => (value ? [{ name, value, read_at }] : [])));
  const models = $derived(kilns.flatMap(({ value }) => value.models));
  const loaded = $derived(models.filter(({ loaded }) => loaded).length);
  const services = $derived(kilns.flatMap(({ value }) => Object.values(value.services)));

  const isDown = ({ running, health }: Kiln["services"][string]) => running === false || health === "unhealthy";
  const down = $derived(services.filter(isDown).length);
</script>

<Head title="Models">
  {#snippet says()}
    {#if kilns.length}
      <b>{loaded}</b> of {count(models.length, "model")} in GPU memory{kilns.length > 1 ? `, on ${count(kilns.length, "machine")}` : ""}.
      {#if down}<strong class="error">{down} of {count(services.length, "service")} down.</strong>
      {:else if services.length}{count(services.length, "service")} up.{/if}
    {/if}
  {/snippet}
</Head>

{#each kilns as { name, value, read_at } (name)}
  <section class="kiln">
    <div class="over"><h2><Name {name} /></h2><span class="none">read <Ago at={read_at} /></span></div>
    <div class="pair">
      <table>
        <thead><tr><th>Model</th><th class="number">State</th></tr></thead>
        <tbody>
          {#each value.models.toSorted((a, b) => Number(b.loaded) - Number(a.loaded)) as { id, loaded, configured, runtime }}
            <tr>
              <td class="path">{id}
                {#if enabled(name) && loaded != null && (runtime === "ollama" || runtime === "strata") && id.startsWith(`${runtime}/`)}
                  {#if configured === false}
                    <small class="none">Select in Kiln first</small>
                  {:else}
                    <ActionButton label={loaded ? "Unload" : "Load"}
                      target={{ machine: name, kind: loaded ? "unload" : "load", model: id }} />
                  {/if}
                {/if}
              </td>
              <td class="number"><span class="dot {loaded ? 'good' : 'absent'}">{loaded == null ? "unknown" : loaded ? "loaded" : "installed"}</span></td>
            </tr>
          {:else}
            <tr><td colspan="2" class="none">No model is installed.</td></tr>
          {/each}
        </tbody>
      </table>
      <table>
        <thead><tr><th>Service</th><th class="number">State</th></tr></thead>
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
<div class="notes">{#each problems("Kiln", all) as text}<p>{text}</p>{/each}</div>
