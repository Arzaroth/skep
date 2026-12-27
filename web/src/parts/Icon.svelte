<script lang="ts" module>
  export const ICONS = {
    skep: "M12 3 7.5 5.6v5.2L12 13.4l4.5-2.6V5.6zM7.5 10.8 3 13.4v5L7.5 21l4.5-2.6v-5M16.5 10.8l4.5 2.6v5L16.5 21 12 18.4",
    jobs: "m12 3 9 4.5-9 4.5-9-4.5zM3 12l9 4.5 9-4.5M3 16.5 12 21l9-4.5",
    agents: "M5 9h14v10H5zM12 9V5M9.5 13.5v1M14.5 13.5v1M2 13v3M22 13v3M12 5h.01",
    activity: "M3 12h4l3-8 4 16 3-8h4",
    alert: "M12 4 3 19.5h18zM12 10v4M12 16.8h.01",
    search: "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.5 15.5 20 20",
  };
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  let { name }: { name: IconName } = $props();
</script>

<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[name]} /></svg>
