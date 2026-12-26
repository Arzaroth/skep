<script lang="ts">
  import { past } from "./lib/activity.svelte.ts";
  import { hub } from "./lib/hub.svelte.ts";
  import { GROUPS, PAGES, type Page } from "./lib/route.ts";
  import { router } from "./lib/router.svelte.ts";
  import { finder } from "./lib/search.svelte.ts";
  import Icon from "./parts/Icon.svelte";
  import Activity from "./views/Activity.svelte";
  import Agents from "./views/Agents.svelte";
  import Inspection from "./views/Inspection.svelte";
  import Jobs from "./views/Jobs.svelte";
  import Login from "./views/Login.svelte";
  import MachineView from "./views/Machine.svelte";
  import Machines from "./views/Machines.svelte";
  import Models from "./views/Models.svelte";
  import Overview from "./views/Overview.svelte";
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

  let pageMenu = $state<HTMLElement>();
  $effect(() => {
    void route.view;
    const menu = pageMenu;
    const link = menu?.querySelector<HTMLElement>('[aria-current="page"]');
    if (!menu || !link) return;
    const observer = new ResizeObserver(() => {
      if (menu.scrollWidth <= menu.clientWidth) return;
      const left = link.getBoundingClientRect().left - menu.getBoundingClientRect().left;
      menu.scrollLeft += left - (menu.clientWidth - link.offsetWidth) / 2;
    });
    observer.observe(menu);
    for (const item of menu.querySelectorAll("a")) observer.observe(item);
    return () => observer.disconnect();
  });

  const isOn = (page: Page) => route.view === page || (page === "machines" && route.view === "machine");
</script>

<svelte:head><title>{place ? `${place} - skep` : "skep"}</title></svelte:head>

{#if hub.isOut}
  <Login />
{:else if !hub.state}
  {#if hub.lost}
    <main class="alone"><h1>{hub.lost}.</h1><p>Trying again.</p></main>
  {/if}
{:else}
  <div class="bar">
    <div>
      <a class="name" href="/"><img src="/icon.svg" alt="" width="28" height="28" />skep</a>
      <nav aria-label="Pages" bind:this={pageMenu}>
        {#each GROUPS as pages, index}
          <div>
            {#if index === 0}
              <a href="/" aria-current={route.view === "overview" ? "page" : undefined}><Icon name="overview" />Overview</a>
            {/if}
            {#each pages as page (page)}
              <a href="/{page}" aria-current={isOn(page) ? "page" : undefined}><Icon name={page} />{PAGES[page]}</a>
            {/each}
          </div>
        {/each}
      </nav>
      <button class="quiet" onclick={() => hub.logOut()}>Log out</button>
    </div>
  </div>
  <main>
    {#if hub.lost}<p class="lost" role="status">{hub.lost}. These figures are old.</p>{/if}
    {#key router.path}
      <svelte:boundary onerror={(problem) => console.error(problem)}>
        {#if route.view === "overview"}
          <Overview state={hub.state} />
        {:else if machine}
          {#key machine.name}<MachineView {machine} />{/key}
        {:else if route.view === "machines"}
          <Machines {machines} />
        {:else if route.view === "jobs"}
          <Jobs {machines} />
        {:else if route.view === "storage"}
          <Storage {machines} />
        {:else if route.view === "search"}
          <Search />
        {:else if route.view === "activity"}
          <Activity {machines} />
        {:else if route.view === "router" || route.view === "maintenance"}
          {#key route.view}<Inspection view={route.view} {machines} />{/key}
        {:else if route.view === "tokens"}
          <Tokens {machines} />
        {:else if route.view === "quotas"}
          <Quotas {machines} />
        {:else if route.view === "models"}
          <Models {machines} />
        {:else if route.view === "agents"}
          <Agents compared={hub.setups} lost={hub.setupsLost} />
        {:else}
          <div class="alone"><h1>There is nothing here</h1><p><a href="/">Go to the overview</a></p></div>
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
