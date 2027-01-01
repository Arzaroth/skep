<script lang="ts" module>
  export const ICONS = {
    skep: "M12 3 7.5 5.6v5.2L12 13.4l4.5-2.6V5.6zM7.5 10.8 3 13.4v5L7.5 21l4.5-2.6v-5M16.5 10.8l4.5 2.6v5L16.5 21 12 18.4",
    machines: "M3 4h18v12H3zM12 16v4m-5 0h10M6 9h3l2-2 2 6 2-3h3",
    storage: "M3 14 6 5h12l3 9m-18 0h18v5H3zM6 16.5h.2m3 0h.2",
    usage: "M4 20v-6m5 6V4m5 16V9m5 11V6",
    tools: "M14 7 17 10 21 6a6 6 0 0 1-7.5 7.5l-7 7-3-3 7-7A6 6 0 0 1 18 3z",
    jobs: "m12 3 9 4.5-9 4.5-9-4.5zM3 12l9 4.5 9-4.5M3 16.5 12 21l9-4.5",
    agents: "M5 9h14v10H5zM12 9V5M9.5 13.5v1M14.5 13.5v1M2 13v3M22 13v3M12 5h.01",
    activity: "M3 12h4l3-8 4 16 3-8h4",
    alert: "M12 4 3 19.5h18zM12 10v4M12 16.8h.01",
    logout: "M10 4H4v16h6M9 12h12m-5-5 5 5-5 5",
    filter: "M3 7h3m4 0h11M3 17h11m4 0h3M10 7a2 2 0 1 1-4 0 2 2 0 0 1 4 0Zm8 10a2 2 0 1 1-4 0 2 2 0 0 1 4 0Z",
    next: "m9 5 7 7-7 7",
    play: "M6 4l13 8-13 8Z",
    clock: "M12 7v5l3 2M21.5 12a9.5 9.5 0 1 1-19 0 9.5 9.5 0 0 1 19 0Z",
    search: "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.5 15.5 20 20",
  };
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  let { name }: { name: IconName } = $props();
</script>

<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[name]} /></svg>
