<script lang="ts" module>
  export const ICONS = {
    overview: "M12 3 7.5 5.6v5.2L12 13.4l4.5-2.6V5.6zM7.5 10.8 3 13.4v5L7.5 21l4.5-2.6v-5M16.5 10.8l4.5 2.6v5L16.5 21 12 18.4",
    machines: "M3 5h18v11H3zM8 20h8M12 16v4",
    jobs: "m12 3 9 4.5-9 4.5-9-4.5zM3 12l9 4.5 9-4.5M3 16.5 12 21l9-4.5",
    storage: "M4 6c0-1.7 3.6-3 8-3s8 1.3 8 3-3.6 3-8 3-8-1.3-8-3zM4 6v12c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12c0 1.7 3.6 3 8 3s8-1.3 8-3",
    tokens: "M5 20v-7M12 20V4M19 20v-11",
    quotas: "M4 18a9 9 0 1 1 16 0M12 14l4-5",
    models: "M7 7h10v10H7zM10 3v4M14 3v4M10 17v4M14 17v4M3 10h4M3 14h4M17 10h4M17 14h4",
    agents: "M5 9h14v10H5zM12 9V5M9.5 13.5v1M14.5 13.5v1M2 13v3M22 13v3M12 5h.01",
    router: "M5 12h5m0 0 5-6h4m-9 6 5 6h4M16 3l3 3-3 3m0 6 3 3-3 3",
    maintenance: "M14 5a5 5 0 0 0-5 7l-6 6 3 3 6-6a5 5 0 0 0 7-6l-3 3-4-4 3-3z",
    activity: "M3 12h4l3-8 4 16 3-8h4",
    alert: "M12 4 3 19.5h18zM12 10v4M12 16.8h.01",
    search: "M10.5 4a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13zM15.5 15.5 20 20",
    clean: "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5",
    more: "m9 5 7 7-7 7",
  };
  export type IconName = keyof typeof ICONS;
</script>

<script lang="ts">
  let { name }: { name: IconName } = $props();
</script>

<svg class="icon" viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[name]} /></svg>
