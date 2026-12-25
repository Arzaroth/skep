import { defineConfig } from "vite";

const hub = process.env.SKEP_HUB ?? "http://127.0.0.1:7077";

export default defineConfig({
  server: { proxy: { "/api": hub, "/icon.svg": hub } },
  build: {
    modulePreload: false,
    rollupOptions: {
      output: { entryFileNames: "app.js", assetFileNames: "app[extname]", codeSplitting: false },
    },
  },
});
