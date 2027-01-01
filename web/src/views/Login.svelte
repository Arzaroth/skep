<script lang="ts">
  import { reason } from "../lib/api.ts";
  import { hub } from "../lib/hub.svelte.ts";

  let password = $state("");
  let error = $state("");
  let field: HTMLInputElement;
  const left = $derived(
    hub.stillIn ? "The hub did not confirm the log out. This browser may still be logged in." : "",
  );

  $effect(() => field.focus());

  async function enter(event: SubmitEvent) {
    event.preventDefault();
    try {
      await hub.logIn(password);
    } catch (problem) {
      error = `${reason(problem)}.`;
      field.select();
    }
  }
</script>

<main class="login">
  <form onsubmit={enter}>
    <h1><img src="/icon.svg" alt="" width="52" height="52" />skep</h1>
    <label for="password">Password</label>
    <input
      id="password"
      type="password"
      autocomplete="current-password"
      required
      bind:value={password}
      bind:this={field}
    />
    <button class="apply" type="submit">Log in</button>
    <p class="error" role="alert">{error || left}</p>
  </form>
</main>
