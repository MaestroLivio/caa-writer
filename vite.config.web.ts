import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";

// Build statica della PWA.
//
// `base: "./"` rende i percorsi relativi: la stessa cartella funziona alla
// radice del dominio, in una sottocartella e persino aperta da un server
// locale senza configurazione. Il service worker (`public/sw.js`) e il
// manifest (`public/manifest.webmanifest`) sono copiati così come sono.
export default defineConfig({
  plugins: [svelte()],
  base: "./",
  build: {
    target: "es2021",
    sourcemap: false,
    outDir: "dist-web",
    emptyOutDir: true,
    rollupOptions: {
      output: {
        manualChunks: {
          icons: ["lucide"],
          prosemirror: [
            "prosemirror-state",
            "prosemirror-view",
            "prosemirror-model",
            "prosemirror-schema-list",
            "prosemirror-tables",
            "prosemirror-history",
            "prosemirror-keymap",
            "prosemirror-commands",
          ],
        },
      },
    },
  },
});
