<script lang="ts">
  import { hub } from "./lib/hub.svelte.ts";
  import { machinePath } from "./lib/route.ts";
  import { router } from "./lib/router.svelte.ts";
  import Ago from "./parts/Ago.svelte";
  import Login from "./views/Login.svelte";
  import MachineView from "./views/Machine.svelte";
  import Models from "./views/Models.svelte";
  import Overview from "./views/Overview.svelte";
  import Quotas from "./views/Quotas.svelte";
  import Setups from "./views/Setups.svelte";

  const TOOLS = [["/quotas", "Quotas"], ["/models", "Models"], ["/setups", "Agent setups"]] as const;

  const route = $derived(router.route);
  const machines = $derived(hub.state?.machines ?? []);
  const machine = $derived(route.view === "machine" ? machines.find(({ name }) => name === route.name) : undefined);
  const place = $derived(
    route.view === "machine" ? route.name : TOOLS.find(([path]) => path === router.path)?.[1],
  );
</script>

<svelte:head><title>{place ? `${place} - skep` : "skep"}</title></svelte:head>

{#snippet link(path: string, text: string)}
  <a href={path} aria-current={router.path === path ? "page" : undefined}>{text}</a>
{/snippet}

{#if hub.isOut}
  <Login />
{:else if !hub.state}
  {#if hub.lost}
    <main class="alone"><h1>{hub.lost}.</h1><p>Trying again.</p></main>
  {/if}
{:else}
  <div class="app">
    <aside>
      <a class="name" href="/"><img src="/icon.svg" alt="" width="32" height="32" />skep</a>
      <nav aria-label="Pages">
        {@render link("/", "Overview")}
        {#each machines as { name } (name)}{@render link(machinePath(name), name)}{/each}
        {#each TOOLS as [path, text] (path)}{@render link(path, text)}{/each}
      </nav>
      <p class="read">Read <Ago at={hub.state.now} /></p>
      <button class="quiet" onclick={() => hub.logOut()}>Log out</button>
    </aside>
    <main>
      {#if hub.lost}<p class="lost" role="status">{hub.lost}. These figures are old.</p>{/if}
      {#if route.view === "overview"}
        <Overview state={hub.state} />
      {:else if machine}
        {#key machine.name}<MachineView {machine} />{/key}
      {:else if route.view === "quotas"}
        <Quotas {machines} />
      {:else if route.view === "models"}
        <Models {machines} />
      {:else if route.view === "setups"}
        <Setups compared={hub.setups} lost={hub.setupsLost} />
      {:else}
        <h1>There is nothing here</h1>
        <p><a href="/">Go to the overview</a></p>
      {/if}
    </main>
  </div>
{/if}
