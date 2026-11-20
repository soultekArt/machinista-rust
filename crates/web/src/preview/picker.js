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
  // 0081: a click on a control is the visitor using the page, not a pick. Links, buttons and form
  // fields (and their labels/summaries) reach the page untouched while Inspect is open; any other
  // element still picks. The exception is a component that is itself a control (the tarot card is
  // a button with `data-proto`): that one is picked, or its content could never be edited.
  const CONTROL =
    'a, button, input, select, textarea, label, summary, [contenteditable="true"], [contenteditable=""], [role="button"], [role="link"], [role="tab"], [role="checkbox"], [role="switch"], [role="combobox"], [role="menuitem"]';
  // 0085: a section's disclosure header (`summary`) is a control, but picking it should select the
  // section it opens — that is how a reviewer comments on a group — so it is not a plain control.
  const isDisclosure = (element) =>
    element.tagName === 'SUMMARY' && element.closest('[id], [data-proto]') !== null;
  const isPlainControl = (event) => {
    if (!(event.target instanceof Element)) return false;
    const control = event.target.closest(CONTROL);
    const component = event.target.closest('[data-proto]');
    if (control && isDisclosure(control)) return false;
    return control !== null && control !== component;
  };
  document.addEventListener('click', (event) => {
    if (!picking) return;
    if (isPlainControl(event)) return;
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
  // 0081: the same rule as the picker above — controls reach the page, they are not picks.
  const controlSelector =
    'a, button, input, select, textarea, label, summary, [contenteditable="true"], [contenteditable=""], [role="button"], [role="link"], [role="tab"], [role="checkbox"], [role="switch"], [role="combobox"], [role="menuitem"]';
  document.addEventListener('click', (event) => {
    if (document.documentElement.dataset.previewPick !== 'on') return;
    if (event.target instanceof Element) {
      const control = event.target.closest(controlSelector);
      const component = event.target.closest('[data-proto]');
      // 0085: a disclosure header picks the section it belongs to; the picker above already sent
      // its precise id, and the section has no `data-proto` to pair, so nothing is posted here.
      const disclosure =
        control && control.tagName === 'SUMMARY' && control.closest('[id], [data-proto]') !== null;
      if (disclosure) return;
      if (control && control !== component) return;
    }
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

