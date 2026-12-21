// Offline, and a first paint that doesn't wait on the network.
//
// The app is a static drop whose bulk is one large wasm module, and
// everything it plays is already on the device — so once the shell is
// cached there is nothing a running session needs the network for. A
// link battle does, obviously, and so does the patch repo; both are
// cross-origin and this deliberately doesn't touch them.
//
// The policy is cache-first, a cache to a build. A rebuild changes this
// file, so the browser installs a new worker with a cache of its own
// beside the one in use; nothing is ever put into a cache after that, so
// no page gets files of two builds. The new worker takes over when a page
// says so (index.html, before anyone has touched it), or once no page of
// the old build is open: never under a game being played, which may yet
// load a worker thread's script.

// Both of these are filled in by build.sh from what the build actually
// produced. The shell is generated rather than listed because
// wasm-bindgen emits a `snippets/` tree whose paths nobody chooses --
// hand-maintaining the list means booting offline works until the day
// it silently doesn't. The version is a digest of those same files, so
// a rebuild lands in a new cache and the old one is dropped.
const CACHE = "tango-__BUILD_ID__";
const SHELL = __SHELL__;

self.addEventListener("install", (event) => {
    event.waitUntil(
        (async () => {
            const cache = await caches.open(CACHE);
            // `no-cache`: each file is asked for, so what the HTTP cache
            // has of the build before isn't taken for this one's; but what
            // the page has just loaded isn't sent twice.
            await cache.addAll(SHELL.map((url) => new Request(url, { cache: "no-cache" })));
        })(),
    );
});

self.addEventListener("message", (event) => {
    if (event.data !== "take-over") return;
    event.waitUntil(
        (async () => {
            // (Another page may be in the middle of a game.)
            const pages = await self.clients.matchAll({ type: "window", includeUncontrolled: true });
            if (pages.length === 1) await self.skipWaiting();
        })(),
    );
});

self.addEventListener("activate", (event) => {
    event.waitUntil(
        (async () => {
            for (const key of await caches.keys()) {
                if (key !== CACHE) await caches.delete(key);
            }
            await self.clients.claim();
        })(),
    );
});

self.addEventListener("fetch", (event) => {
    const request = event.request;
    if (request.method !== "GET") return;

    const url = new URL(request.url);
    // Same-origin only. The matchmaking socket and the patch repo are
    // someone else's, and a cached patch index would be a stale one.
    if (url.origin !== self.location.origin) return;

    event.respondWith(
        (async () => {
            const cache = await caches.open(CACHE);
            return (await cache.match(request)) || fetch(request);
        })(),
    );
});
