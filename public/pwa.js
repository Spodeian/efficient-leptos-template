// Registers the service worker, which keeps the site working offline once visited.
// Not inside the desktop or mobile app: it already holds every file, and a cached copy
// would outlive an app update.
if ('serviceWorker' in navigator && !window.__TAURI_INTERNALS__) {
  addEventListener('load', () => {
    navigator.serviceWorker.register('/sw.js').catch((e) => console.warn('service worker', e));
  });
}
