<script lang="ts">
  import { hub } from "../lib/hub.svelte.ts";
  import { pagePath, sectionOf, SECTIONS } from "../lib/route.ts";
  import { router } from "../lib/router.svelte.ts";
  import { chooseTheme, themes, type Theme } from "../lib/theme.ts";
  import Icon from "./Icon.svelte";
  import SearchField from "./SearchField.svelte";

  const icons = { Machines: "machines", Jobs: "jobs", Storage: "storage", Usage: "usage", Tools: "tools", Activity: "activity" } as const;
  let theme = $state(document.documentElement.dataset.theme as Theme);
  let more = $state<HTMLDialogElement>();
  const here = $derived(sectionOf(router.route.view));
</script>

<header class="bar">
  <div>
    <a class="name" href="/"><img src="/icon.svg" alt="" width="28" height="28" />skep</a>
    <nav aria-label="Pages">
      {#each SECTIONS as section (section.name)}
        <a href={pagePath(section.pages[0])} aria-current={here === section ? "true" : undefined}><Icon name={icons[section.name as keyof typeof icons]} />{section.name}</a>
      {/each}
    </nav>
    <SearchField />
    <label class="theme" title="Theme · {theme}">
      <svg aria-hidden="true" width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8">
        <circle cx="12" cy="12" r="9" />
        <path d="M12 3a9 9 0 0 1 0 18Z" fill="currentColor" stroke="none" />
      </svg>
      <select aria-label="Theme" bind:value={() => theme, (name) => { theme = name; chooseTheme(name); }}>
        {#each themes as name}<option value={name}>{name}</option>{/each}
      </select>
    </label>
    <button aria-label="Log out" title="Log out" onclick={() => hub.logOut()}><Icon name="logout" /></button>
  </div>
</header>

<nav class="dock" aria-label="Mobile pages">
  <a href="/" aria-current={router.path === "/" ? "page" : undefined}><Icon name="skep" />Overview</a>
  <a href="/machines" aria-current={router.path.startsWith("/machines") ? "page" : undefined}><Icon name="machines" />Machines</a>
  <a href="/jobs" aria-current={router.path === "/jobs" ? "page" : undefined}><Icon name="jobs" />Jobs</a>
  <button aria-haspopup="dialog" onclick={() => more?.showModal()}>
    <svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h1m6 0h1m6 0h1" /></svg>
    More
  </button>
</nav>
<dialog class="more-pages" bind:this={more} aria-label="More pages">
  <form method="dialog" class="over"><h2>More pages</h2><button>Close</button></form>
  {#each SECTIONS.slice(2) as section}
    <a href={pagePath(section.pages[0])} aria-current={here === section ? "true" : undefined} onclick={() => more?.close()}>
      <Icon name={icons[section.name as keyof typeof icons]} />{section.name}
    </a>
  {/each}
  <a href="/search" onclick={() => more?.close()}><Icon name="search" />Search</a>
</dialog>
