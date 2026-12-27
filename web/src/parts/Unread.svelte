<script lang="ts">
  let { isLinked }: { isLinked: boolean } = $props();
</script>

{#if isLinked}
  <p class="error" role="status">No machine could be read, so what they hold is not known.</p>
{:else}
  <p class="none">No machine is linked yet. <a href="/">Link one</a></p>
{/if}
