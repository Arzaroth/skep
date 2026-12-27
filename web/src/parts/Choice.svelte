<script lang="ts" generics="Value extends string | number">
  interface Props {
    label: string;
    options: readonly (readonly [Value, string, number?])[];
    value: Value;
  }
  let { label, options, value = $bindable() }: Props = $props();
</script>

<div class="choice" role="group" aria-label={label}>
  {#each options as [key, text, count] (key)}
    <button type="button" aria-pressed={key === value} onclick={() => (value = key)}>
      {text}{#if count !== undefined}<small>{count}</small>{/if}
    </button>
  {/each}
</div>
