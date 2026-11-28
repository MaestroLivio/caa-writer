import { mount } from "svelte";
import "./app.css";
import App from "./App.svelte";
import { installNoZoom } from "./lib/web/no-zoom";

// La pagina non deve essere ridimensionata dal browser: la scala è gestita
// dall'app (`--ui-scale`) e il foglio ha misure fisiche.
installNoZoom();

const target = document.getElementById("app");
if (!target) {
  throw new Error("elemento #app mancante in index.html");
}

const app = mount(App, { target });

// La PWA funziona solo su http/https: con `file://` il service worker non è
// disponibile e l'app resta comunque utilizzabile senza cache offline.
const isTauriRuntime = "__TAURI_INTERNALS__" in window;
// Solo nella build di produzione: in sviluppo una cache del service worker
// nasconderebbe gli aggiornamenti di Vite.
if (
  import.meta.env.PROD &&
  !isTauriRuntime &&
  "serviceWorker" in navigator &&
  location.protocol.startsWith("http")
) {
  window.addEventListener("load", () => {
    const scope = new URL("./", document.baseURI);
    navigator.serviceWorker
      .register(new URL("sw.js", document.baseURI), { scope: scope.pathname })
      .catch(() => {
        /* senza service worker la PWA funziona, ma senza cache offline */
      });
    // Alla prima visita gli asset con hash non passano dal service worker:
    // senza questo elenco la prima riapertura offline mostrerebbe solo la
    // shell senza JavaScript. Si inviano i file già caricati, così la seconda
    // apertura funziona anche senza rete.
    void navigator.serviceWorker.ready
      .then(() => {
        const controller = navigator.serviceWorker.controller;
        if (!controller) return;
        const urls = performance
          .getEntriesByType("resource")
          .map((entry) => entry.name)
          .filter((url) => url.startsWith(location.origin));
        controller.postMessage({ type: "cache-assets", urls: [...new Set(urls)] });
      })
      .catch(() => {
        /* nessuna cache: l'app resta utilizzabile online */
      });
  });
}

export default app;
