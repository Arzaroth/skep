<script lang="ts">
  import { past } from "./lib/activity.svelte.ts";
  import { hub } from "./lib/hub.svelte.ts";
  import { PAGES, type Page } from "./lib/route.ts";
  import { router } from "./lib/router.svelte.ts";
  import { finder } from "./lib/search.svelte.ts";
  import ActionDialog from "./parts/ActionDialog.svelte";
  import Ago from "./parts/Ago.svelte";
  import Bar from "./parts/Bar.svelte";
  import Tabs from "./parts/Tabs.svelte";
  import Activity from "./views/Activity.svelte";
  import Agents from "./views/Agents.svelte";
  import Inspection from "./views/Inspection.svelte";
  import Jobs from "./views/Jobs.svelte";
  import Login from "./views/Login.svelte";
  import MachineView from "./views/Machine.svelte";
  import Machines from "./views/Machines.svelte";
  import Models from "./views/Models.svelte";
  import Quotas from "./views/Quotas.svelte";
  import Search from "./views/Search.svelte";
  import Storage from "./views/Storage.svelte";
  import Tokens from "./views/Tokens.svelte";

  const route = $derived(router.route);
  const machines = $derived(hub.state?.machines ?? []);
  const machine = $derived(route.view === "machine" ? machines.find(({ name }) => name === route.name) : undefined);
  const place = $derived(
    route.view === "machine" ? route.name : route.view in PAGES ? PAGES[route.view as Page] : undefined,
  );
  $effect(() => {
    if (!hub.isOut) return;
    finder.forget();
    past.forget();
  });
</script>

<svelte:head><title>{place ? `${place} - skep` : "skep"}</title></svelte:head>

{#if hub.isOut}
  <Login />
{:else if !hub.state}
  {#if hub.lost}
    <main class="alone"><h1>{hub.lost}.</h1><p>Trying again.</p></main>
  {/if}
{:else}
  <Bar />
  <ActionDialog />
  <main>
    {#if hub.lost}<p class="lost" role="status">{hub.lost}. These figures were read <Ago at={hub.state.now} />.</p>{/if}
    <Tabs />
    {#key router.path}
      <svelte:boundary onerror={(problem) => console.error(problem)}>
        {#if machine}
          <MachineView {machine} />
        {:else if route.view === "machines"}
          <Machines state={hub.state} />
        {:else if route.view === "jobs"}
          <Jobs {machines} />
        {:else if route.view === "storage"}
          <Storage {machines} />
        {:else if route.view === "search"}
          <Search />
        {:else if route.view === "activity"}
          <Activity {machines} />
        {:else if route.view === "router" || route.view === "maintenance" || route.view === "dotfiles"}
          <Inspection view={route.view} {machines} />
        {:else if route.view === "tokens"}
          <Tokens {machines} />
        {:else if route.view === "quotas"}
          <Quotas {machines} />
        {:else if route.view === "models"}
          <Models {machines} />
        {:else if route.view === "agents"}
          <Agents compared={hub.setups} lost={hub.setupsLost} />
        {:else}
          <div class="alone"><h1>There is nothing here</h1><p><a href="/">Go to the machines</a></p></div>
        {/if}
        {#snippet failed(problem)}
          <div class="alone">
            <h1>This page failed</h1>
            <p class="error">{problem instanceof Error ? problem.message : String(problem)}</p>
          </div>
        {/snippet}
      </svelte:boundary>
    {/key}
  </main>
{/if}
