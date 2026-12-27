<script lang="ts">
  import { count } from "../lib/fleet.ts";
  import { comparable, differing, packages, search, type Stock } from "../lib/inspect.ts";
  import Name from "./Name.svelte";

  const STEP = 40;

  let { stocks, failed }: { stocks: Stock[]; failed: { name: string; error: string }[] } = $props();

  let wanted = $state("");
  let machine = $state("");
  let shown = $state(STEP);

  const all = $derived(packages(stocks));
  const alike = $derived(comparable(stocks));
  const drifted = $derived(all.filter((one) => differing(one, alike).length));
  const isSearch = $derived(!!wanted.trim());
  const single = $derived(stocks.find((stock) => stock.machine === machine));
  const available = $derived(single ? all.filter((one) => one.versions[single.machine] !== undefined) : all);
  const found = $derived(isSearch ? search(available, wanted) : single ? available : drifted);
  const columns = $derived(single ? [single] : isSearch ? stocks : alike);
  const isCut = ({ found }: Stock) => (found.count ?? 0) > (found.packages?.length ?? 0);
</script>

<section class="block">
  <div class="over">
    <h2>Packages</h2>
    <div class="picks">
      <select aria-label="Package list" bind:value={() => single?.machine ?? "", (value) => { machine = value; shown = STEP; }}>
        <option value="">{isSearch ? "All machines" : "Version differences"}</option>
        {#each stocks as stock (stock.machine)}<option value={stock.machine}>{stock.machine}</option>{/each}
      </select>
      <input type="search" aria-label="Find a package" placeholder="Find a package" bind:value={wanted} oninput={() => (shown = STEP)} />
    </div>
  </div>
  <p class="says">
    {#each stocks as stock (stock.machine)}
      <span><b>{(stock.found.count ?? 0).toLocaleString("en-GB")}</b> on {stock.machine}, from {stock.found.manager}{isCut(stock) ? `, of which it sent ${stock.found.packages?.length.toLocaleString("en-GB")}` : ""}.</span>{" "}
    {/each}
    {#each failed as { name, error } (name)}<span class="error">{name}: {error}.</span>{/each}
  </p>
  {#if stocks.length}
    <p class="about" role="status">
      {#if single}
        {count(found.length, "package")} on {single.machine}{isCut(single) ? " in the reported list" : ""}.
      {:else if isSearch}
        {found.length ? `${count(found.length, "package")} found.` : "No package has this name or version."}
      {:else if !alike.length}
        Type a name or a version to find it on every machine.
      {:else if found.length}
        {found.length === 1 ? "One package differs" : `${found.length.toLocaleString("en-GB")} packages differ`} between machines that share a package manager. Type a name to find any other.
      {:else}
        No version differs between machines that share a package manager. Type a name to find a package.
      {/if}
    </p>
  {/if}
  {#if found.length}
    <div class="scroll">
      <table class="rows checks packages">
        <thead><tr><th>Package</th>{#each columns as { machine } (machine)}<th><Name name={machine} /></th>{/each}</tr></thead>
        <tbody>
          {#each found.slice(0, shown) as one (one.name)}
            {const drift = $derived(isSearch && !single ? differing(one, stocks) : [])}
            <tr>
              <td class="path">{one.name}</td>
              {#each columns as stock (stock.machine)}
                {const version = $derived(one.versions[stock.machine])}
                <td data-label={stock.machine} class={{ drift: drift.includes(stock.machine), none: !version }}>{version ?? (isCut(stock) ? "not sent" : "not installed")}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    {#if found.length > shown}
      <button class="more" onclick={() => (shown += STEP * 2)}>Show {Math.min(STEP * 2, found.length - shown)} more</button>
    {/if}
  {/if}
</section>
