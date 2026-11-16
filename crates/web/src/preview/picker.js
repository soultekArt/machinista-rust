(() => {
  if (globalThis.__previewPicker) return;
  globalThis.__previewPicker = true;
  // Picking is off until the shell says otherwise: with Inspect closed the frame is the app, and a
  // reviewer must be able to use it (forms, links). The shell turns picking on when Inspect opens.
  let picking = false;
  document.documentElement.dataset.previewPick = '';
  addEventListener('message', (event) => {
    if (event.origin === location.origin && event.data && event.data.type === 'preview-pick-mode') {
      picking = event.data.on === true;
      document.documentElement.dataset.previewPick = picking ? 'on' : '';
    }
  });
  document.addEventListener('click', (event) => {
    if (!picking) return;
    const el = event.target.closest('[id], [data-proto]');
    if (!el) return;
    event.preventDefault();
    event.stopPropagation();
    const own = el.id && !el.id.startsWith('preview-') ? el.id : '';
    parent.postMessage({ type: 'preview-pick', id: own, proto: el.dataset.proto || '' }, location.origin);
  }, true);
})();

// While Inspect is open, picking a `data-proto` component also selects its prototype counterpart,
// so a click on either display lands on the same comment key.
(() => {
  if (globalThis.__previewPairPicker) return;
  globalThis.__previewPairPicker = true;
  document.addEventListener('click', (event) => {
    if (document.documentElement.dataset.previewPick !== 'on') return;
    const hit = event.target.closest('[data-proto]');
    if (!hit) return;
    const twins = [...document.querySelectorAll('[data-proto]')].filter(
      (el) => el.dataset.proto === hit.dataset.proto && el.offsetParent !== null,
    );
    const id = twins.map((el) => el.id).find(Boolean) ?? '';
    parent.postMessage({ type: 'preview-pick', id, proto: hit.dataset.proto }, location.origin);
  }, true);
})();

// Ask the shell for the current mode: the frame may load after the shell sent it.
try {
  parent.postMessage({ type: 'preview-pick-mode-request' }, location.origin);
} catch {}

// Keep the frame flag on client-side navigations. The Dioxus router changes the URL without a
// document load, so a route change would drop `__preview_frame=1`; the shell identifies its frame
// by that URL, and a request without the flag is answered as a shell.
if (new URLSearchParams(location.search).get('__preview_frame') === '1') {
  const keep = () => {
    const url = new URL(location.href);
    if (url.searchParams.get('__preview_frame') === '1') return;
    url.searchParams.set('__preview_frame', '1');
    history.replaceState(history.state, '', url);
  };
  for (const method of ['pushState', 'replaceState']) {
    const original = history[method].bind(history);
    history[method] = (state, title, url) => {
      original(state, title, url);
      keep();
    };
  }
  addEventListener('popstate', keep);
}

