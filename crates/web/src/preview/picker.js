(() => {
  if (globalThis.__previewPicker) return;
  globalThis.__previewPicker = true;
  // Picking is on by default: the frame is the review surface, and the shell's chrome never covers
  // the part of the page a reviewer can see. The shell can still stand the frame down (popups).
  let picking = true;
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
