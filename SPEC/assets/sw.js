// Service worker for offline visits. Static files only: every page and every /__preview route goes
// to the network, because a cached page could resurrect the review shell. `precache()` in
// `crates/server/src/routes/pwa.rs` mirrors this list, and a test keeps the two identical.
const CACHE = "web-app-v1";
const PRECACHE = [
  "/assets/manifest.webmanifest",
  "/assets/icons/favicon.svg",
  "/assets/icons/icon-192.png",
  "/assets/icons/icon-512.png",
  "/assets/icons/icon-maskable-512.png",
  "/assets/hero-dust-road.png",
];

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(PRECACHE)).then(() => self.skipWaiting()));
});

// A new version starts empty: drop every cache that is not this version's.
self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key))))
      .then(() => self.clients.claim()),
  );
});

const STATIC_ORIGINS = ["https://fonts.googleapis.com", "https://fonts.gstatic.com", "https://unpkg.com", "https://cdn.jsdelivr.net"];

self.addEventListener("fetch", (event) => {
  const request = event.request;
  if (request.method !== "GET") return;
  const url = new URL(request.url);
  const sameOrigin = url.origin === self.location.origin;
  // Documents are never cached: a stale page could show review chrome outside preview mode.
  const isStatic = (sameOrigin && url.pathname.startsWith("/assets/")) || STATIC_ORIGINS.includes(url.origin);
  if (!isStatic) return;
  event.respondWith(
    caches.match(request).then((cached) => {
      if (cached) return cached;
      return fetch(request).then((response) => {
        // opaque is a cross-origin CDN response; it is still worth keeping for the offline visit.
        if (response.ok || response.type === "opaque") {
          const copy = response.clone();
          caches.open(CACHE).then((cache) => cache.put(request, copy));
        }
        return response;
      });
    }),
  );
});
