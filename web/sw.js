// Keeps a complete copy of the game on the device, so it runs without a network.
const CACHE = "untitled-rpg-__VERSION__";
// The paintings, grounds and tunes of all places are many. Each comes in when it is first asked
// for, and stays until it changes.
const PLACES = "untitled-rpg-places-__PLACES__";
const isPlace = (url) => /\/ui\/(land|places)\/|\/music\//.test(url.pathname);
const FILES = [
  "./", "style.css", "menu.css", "drawn.css", "places.css", "places.js", "zones.js", "places-list.js", "draw-in.js", "title.css", "title.js", "main.js", "warm.js", "settings.js", "input.js", "menu.js", "debug.js", "tones.js", "sound.js",
  "game.js", "game_bg.wasm", "music-list.js", "manifest.webmanifest",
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
    names.filter((n) => n.startsWith("untitled-rpg-") && n !== CACHE && n !== PLACES).map((n) => caches.delete(n))))
    // From the first visit on, so that the place one is in is kept at once.
    .then(() => self.clients.claim()));
});

self.addEventListener("fetch", (e) => {
  const url = new URL(e.request.url);
  if (e.request.method !== "GET" || url.origin !== location.origin) return;
  if (isPlace(url)) {
    return e.respondWith(caches.open(PLACES).then(async (c) => {
      const known = await c.match(e.request, { ignoreSearch: true });
      if (known) return known;
      const answer = await fetch(e.request);
      if (answer.ok) await c.put(e.request, answer.clone()).catch(() => {});
      return answer;
    }));
  }
  e.respondWith(caches.open(CACHE).then(async (c) =>
    (await c.match(e.request, { ignoreSearch: true })) ??
    (e.request.mode === "navigate" ? await c.match("./") : null) ??
    fetch(e.request)));
});
