// Inspect sidebar: pick an element, attach a comment, list comments for the current view.
(() => {
  const bar = document.getElementById("preview-bar");
  const compare = document.getElementById("preview-compare");
  const frame = document.getElementById("preview-prototype");
  const implemented = document.getElementById("preview-implemented");
  const panel = document.getElementById("preview-inspect");
  if (!bar || !compare || !frame || !implemented || !panel) return;

  const view = frame.dataset.view;
  let picked = { id: "", proto: "" };
  // Current run, handled comments out of the way by default.
  //   active = this run, still actionable | open = every run, still actionable
  //   all    = this run, validated and skipped included (archived never)
  let scope = "active";
  // Unknown views have no prototype: only the implemented side is shown.
  let hasPrototype = true;

  const statusFor = (code) =>
    ({ 400: "The request was rejected.", 422: "Write a comment first.", 503: "PocketBase is not configured." }[code] ||
      "Could not reach PocketBase.");

  // `hidden` is overridden by the fixed/flex classes, so toggling `hidden` on the class list.
  function toggle(el, open) {
    el.classList.toggle("hidden", !open);
  }

  bar.addEventListener("click", (event) => {
    const action = event.target.dataset.previewAction;
    if (!action) return;
    const button = event.target;
    const isOpen = button.getAttribute("aria-expanded") === "true";
    button.setAttribute("aria-expanded", String(!isOpen));
    if (action === "compare") {
      if (!isOpen) {
        // The implemented side re-requests the page without the preview rewrite flag, so the
        // nested frame shows the app itself instead of a second review bar.
        const params = new URLSearchParams(location.search);
        params.set("__preview_frame", "1");
        const path = `${location.pathname}?${params}`;
        frame.src = `/__preview/prototype/${view}`;
        implemented.src = path;
        frame.hidden = !hasPrototype;
      }
      toggle(compare, !isOpen);
    } else {
      if (!isOpen) render();
      toggle(panel, !isOpen);
    }
  });

  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

  async function loadComments() {
    const res = await fetch(`/__preview/comments?view=${encodeURIComponent(view)}&scope=${scope}`);
    if (!res.ok) throw new Error(statusFor(res.status));
    return res.json();
  }

  function filterBar() {
    const chip = (value, label) => {
      const active = scope === value;
      const style = active
        ? "bg-brut-text text-brut-canvas border-brut-text"
        : "bg-transparent text-brut-text border-brut-border hover:border-brut-primary";
      return `<button type="button" data-scope="${value}" aria-pressed="${active}" class="border-2 px-2 py-1 font-mono text-xs uppercase tracking-widest ${style}">${label}</button>`;
    };
    return `<div class="flex flex-wrap gap-2 mb-4" role="group" aria-label="Comment scope">${chip("active", "This run")}${chip("open", "Open")}${chip("all", "All")}</div>`;
  }

  // Status keys are dash-free; labels read like prose.
  const STATUS_LABELS = {
    open: "Open",
    in_progress: "In progress",
    prototype_ready: "Prototype ready",
    implemented: "Implemented",
    validated: "Validated",
    wontfix: "Won't fix",
    archived: "Archived",
  };
  const statusLabel = (key) => STATUS_LABELS[key] ?? key;

  async function render() {
    panel.innerHTML = `<p class="font-mono text-xs uppercase tracking-widest text-brut-muted">Loading comments…</p>`;
    let comments;
    try {
      comments = await loadComments();
    } catch (err) {
      panel.innerHTML = `<p role="alert" class="text-brut-danger">${esc(err.message)}</p>`;
      return;
    }
    panel.innerHTML = `
      <h2 class="text-xl font-bold mb-1">Inspect</h2>
      <p class="font-mono text-xs uppercase tracking-widest text-brut-muted mb-2">${esc(view)} · ${comments.length} ${scope === "all" ? "comment(s)" : "to review"}</p>
      ${filterBar()}
      <div id="inspect-picked" class="border-2 border-brut-border p-3 mb-4 text-brut-muted font-mono text-xs">
        Click an element in the page to select it.
      </div>
      <p id="inspect-root" class="font-mono text-xs text-brut-muted mb-4"></p>
      <label for="inspect-body" class="block font-mono text-xs uppercase tracking-widest text-brut-muted mb-1">Comment</label>
      <textarea id="inspect-body" rows="3" class="w-full bg-brut-canvas border-2 border-brut-border text-brut-text p-2 mb-2 focus-visible:outline-4 focus-visible:outline-offset-2 focus-visible:outline-brut-primary"></textarea>
      <button type="button" id="inspect-save" class="bg-brut-text text-brut-canvas font-mono text-xs uppercase tracking-widest border-2 border-brut-text px-4 py-1 mb-4 hover:border-brut-primary hover:text-brut-primary hover:bg-transparent">Save comment</button>
      <p id="inspect-status" role="status" class="text-sm mb-4"></p>
      <ul id="inspect-list" class="space-y-3 list-none p-0">
        ${comments
          .map(
            (c) => `<li class="border-2 border-brut-border p-3">
              <p class="font-mono text-xs uppercase tracking-widest text-brut-muted">${esc(c.element_id)} · ${esc(statusLabel(c.status))}</p>
              <p class="mt-1">${esc(c.body)}</p></li>`,
          )
          .join("") || `<li class="text-brut-muted">${scope === "all" ? "No comments in this run." : "No comments to review."}</li>`}
      </ul>`;
    document.getElementById("inspect-save").addEventListener("click", save);
    loadRun();
    for (const button of panel.querySelectorAll("[data-scope]")) {
      button.addEventListener("click", () => {
        scope = button.dataset.scope;
        render();
      });
    }
  }

  // Current run and where archived comments live, so "Archived" is not a mystery status.
  async function loadRun() {
    const node = document.getElementById("inspect-root");
    if (!node) return;
    try {
      const res = await fetch("/__preview/run");
      const { run, label } = await res.json();
      node.textContent = `run ${run} · ${label} · archived comments: SPEC/archive`;
    } catch {
      node.textContent = "archived comments: SPEC/archive";
    }
  }

  async function probePrototype() {
    try {
      const res = await fetch(`/__preview/prototype/${view}`, { method: "HEAD" });
      hasPrototype = res.ok;
    } catch {
      hasPrototype = false;
    }
  }
  probePrototype();

  function pick(event) {
    if (!panel.contains(event.target) && !bar.contains(event.target) && !compare.contains(event.target)) {
      const el = event.target.closest("[id], [data-proto]");
      if (!el) return;
      picked = { id: el.id || "", proto: el.dataset.proto || "" };
      const badge = document.getElementById("inspect-picked");
      if (badge) {
        badge.classList.remove("text-brut-muted");
        badge.textContent = picked.id ? `#${picked.id}` : picked.proto;
      }
    }
  }

  async function save() {
    const status = document.getElementById("inspect-status");
    const body = document.getElementById("inspect-body").value.trim();
    if (!picked.id) {
      status.className = "text-sm mb-4 text-brut-danger";
      status.textContent = "Select an element first.";
      return;
    }
    if (!body) {
      status.className = "text-sm mb-4 text-brut-danger";
      status.textContent = "Write a comment first.";
      return;
    }
    const res = await fetch("/__preview/comments", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ view, element_id: picked.id, proto_path: picked.proto, body }),
    });
    if (res.ok) {
      await render();
      document.getElementById("inspect-picked").textContent = `Saved on #${picked.id}`;
      document.getElementById("inspect-status").className = "text-sm mb-4 text-brut-success";
      document.getElementById("inspect-status").textContent = "Comment saved.";
    } else {
      status.className = "text-sm mb-4 text-brut-danger";
      status.textContent = statusFor(res.status);
    }
  }

  document.addEventListener("click", pick, true);
})();
