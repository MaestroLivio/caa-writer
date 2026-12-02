// Service worker della PWA di CAA Writer.
//
// Strategia: la shell (HTML, manifest, icone) è in cache alla prima visita; gli
// asset con hash vengono messi in cache alla prima richiesta. Le navigazioni
// usano la rete e ricadono sull'index in cache, così l'app si apre anche
// offline. Nessuna richiesta verso altri domini viene intercettata.
const CACHE = "caa-writer-shell-v4";
const SHELL = [
  "./",
  "./index.html",
  "./manifest.webmanifest",
  "./icons/icon-192.png",
  "./icons/icon-512.png",
  "./icons/icon-maskable-512.png",
];

self.addEventListener("install", (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(CACHE);
      await cache.addAll(SHELL);
      // Gli asset hanno un nome con hash generato dalla build: qui si legge
      // index.html e si mettono in cache subito, prima che la pagina li
      // richieda. Senza questo passaggio la prima riapertura offline
      // mostrerebbe la shell senza JavaScript.
      try {
        const response = await fetch("./index.html", { cache: "reload" });
        if (response.ok) {
          const html = await response.text();
          const urls = [...html.matchAll(/(?:src|href)="([^"]+)"/g)]
            .map((match) => match[1])
            .filter((url) => url.startsWith("./") || url.startsWith("/"));
          await Promise.all([...new Set(urls)].map((url) => cache.add(url).catch(() => undefined)));
        }
      } catch {
        /* niente elenco: resta la shell, gli asset si cacheranno online */
      }
      await self.skipWaiting();
    })()
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key)))
      )
      .then(() => self.clients.claim())
  );
});

// Gli asset con hash sono noti solo alla pagina che li ha caricati: alla prima
// visita il service worker non li vede passare. La pagina invia l'elenco e qui
// si mettono in cache, così la riapertura offline non resta senza JavaScript.
self.addEventListener("message", (event) => {
  const data = event.data;
  if (!data || data.type !== "cache-assets" || !Array.isArray(data.urls)) return;
  const origin = self.location.origin;
  const urls = data.urls
    .filter((url) => typeof url === "string" && url.startsWith(origin))
    .slice(0, 200);
  event.waitUntil(
    caches.open(CACHE).then((cache) =>
      Promise.all(
        urls.map((url) =>
          cache.match(url).then((cached) => {
            if (cached) return undefined;
            return fetch(url)
              .then((response) => {
                if (response.ok) return cache.put(url, response);
                return undefined;
              })
              .catch(() => undefined);
          })
        )
      )
    )
  );
});

function put(request, response) {
  if (!response || !response.ok || response.type === "opaque") return;
  const copy = response.clone();
  caches.open(CACHE).then((cache) => cache.put(request, copy));
}

// I server di sviluppo e alcuni host statici aggiungono `Vary: Origin` alle
// risposte degli asset. La cache conserva la risposta, ma la richiesta del
// browser (uno script modulo è una richiesta CORS) porta `Origin`, mentre
// quella usata per riempire la cache no: senza `ignoreVary` la ricerca non
// trova nulla e offline l'app resta bianca. Si ripiega sull'URL, che è la
// chiave vera degli asset con hash.
async function matchCached(request) {
  try {
    const found = await caches.match(request, { ignoreVary: true });
    if (found) return found;
  } catch {
    /* motore senza ignoreVary: si prova l'URL */
  }
  try {
    return (await caches.match(request.url)) ?? undefined;
  } catch {
    return undefined;
  }
}

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;

  if (request.mode === "navigate") {
    event.respondWith(
      fetch(request)
        .then((response) => {
          put(request, response);
          return response;
        })
        .catch(async () => (await caches.match("./index.html")) ?? Response.error())
    );
    return;
  }

  event.respondWith(
    matchCached(request).then((cached) => {
      if (cached) return cached;
      return fetch(request).then((response) => {
        put(request, response);
        return response;
      });
    })
  );
});
