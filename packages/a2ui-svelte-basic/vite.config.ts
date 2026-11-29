import { fileURLToPath } from "node:url";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [svelte(), tailwindcss()],

  resolve: {
    alias: [
      {
        find: "@sdui/a2ui-svelte",
        replacement: fileURLToPath(new URL("../a2ui-svelte/src", import.meta.url)),
      },
    ],
  },
});
