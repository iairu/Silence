// Keeps a complete copy of the game on the device, so it runs without a network.
const CACHE = "untitled-rpg-__VERSION__";
const FILES = [
  "./", "style.css", "menu.css", "drawn.css", "places.css", "places.js", "title.css", "title.js", "main.js", "settings.js", "input.js", "menu.js", "debug.js", "sound.js",
  "game.js", "game_bg.wasm", "manifest.webmanifest",
  "icons/icon.svg", "icons/icon-180.png", "icons/icon-192.png", "icons/icon-512.png",
  __DRAWINGS__
];

self.addEventListener("install", (e) => {
  // "reload" skips the browser's own cache, so versions never mix.
  const fresh = FILES.map((f) => new Request(f, { cache: "reload" }));
  e.waitUntil(caches.open(CACHE).then((c) => c.addAll(fresh)));
});

// A new version waits until the game is closed, then replaces the old copy.
self.addEventListener("activate", (e) => {
  e.waitUntil(caches.keys().then((names) => Promise.all(
    names.filter((n) => n.startsWith("untitled-rpg-") && n !== CACHE).map((n) => caches.delete(n)))));
});

self.addEventListener("fetch", (e) => {
  const url = new URL(e.request.url);
  if (e.request.method !== "GET" || url.origin !== location.origin) return;
  e.respondWith(caches.open(CACHE).then(async (c) =>
    (await c.match(e.request, { ignoreSearch: true })) ??
    (e.request.mode === "navigate" ? await c.match("./") : null) ??
    fetch(e.request)));
});
