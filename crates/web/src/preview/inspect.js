// Review shell: the bar and the sidebar are the shell's chrome; the reviewed page lives in one frame
// whose src switches between the app route and the raw prototype (neither carries review chrome).
// Style is the shell stylesheet's (#preview-inspect rules), never Tailwind: the sidebar is built at
// runtime, after Tailwind has compiled what it saw in the page head.
(() => {
  const bar = document.getElementById("preview-bar");
  const frame = document.getElementById("preview-frame");
  const panel = document.getElementById("preview-inspect");
  if (!bar || !frame || !panel) return;

  const root = document.documentElement;
  const view = frame.dataset.view;
  // The app re-renders its page attributes on client-side navigation; read the live document so
  // Inspect follows the page rather than the iframe's initial load.
  const frameData = (name) => {
    try {
      const node = frame.contentDocument?.querySelector(`[data-${name}]`);
      return node?.getAttribute(`data-${name}`) || frame.dataset[name] || "";
    } catch {
      return frame.dataset[name] || "";
    }
  };
  const currentView = () => frameData("view") || view;
  const currentPage = () => frameData("page") || frame.dataset.page || "";
  // Any navigation inside the frame (a link, a reload) must keep asking for the frame document;
  // without the flag the server answers with the whole shell and the frame shows a second bar.
  frame.addEventListener("load", () => {
    const inner = frame.contentWindow;
    const doc = inner?.document;
    if (!doc) return;
    // Last line of defence: a nested shell must never stand. If the server ever answers the frame
    // with a shell, replace it with the clean document; the load above re-runs the interceptors.
    const nested = doc.querySelector("#preview-bar");
    if (nested) {
      const clean = new URL(inner.location.href);
      clean.searchParams.set("__preview_frame", "1");
      // A nested shell's own frame already carries the clean page; borrow that instead of looping.
      const src = nested.getElementById?.("preview-frame")?.getAttribute("src");
      const target = src ? new URL(src, inner.location.href) : clean;
      target.searchParams.set("__preview_frame", "1");
      if (target.href !== inner.location.href) inner.location.replace(target.href);
      return;
    }
    // The frame keeps `?__preview_frame=1` across Dioxus's client-side routing, and the picker is
    // added here rather than by the app: an extra node in the hydrated document would desync
    // Dioxus's event handlers.
    try {
      const keep = () => {
        const url = new URL(inner.location.href);
        if (url.searchParams.get("__preview_frame") === "1") return;
        url.searchParams.set("__preview_frame", "1");
        inner.history.replaceState(inner.history.state, "", url);
      };
      if (!inner.__previewFlagGuard) {
        inner.__previewFlagGuard = true;
        for (const method of ["pushState", "replaceState"]) {
          const original = inner.history[method].bind(inner.history);
          inner.history[method] = (state, title, url) => {
            original(state, title, url);
            keep();
          };
        }
      }
      // A fast (release) bundle hydrates and rewrites the URL before this load handler runs, so the
      // wrappers above never see that first write. Restore the flag for the current URL too; the
      // frame keeps `?__preview_frame=1` in both bundles (ticket 0045).
      keep();
      if (!doc.querySelector("script[data-preview-picker]")) {
        const picker = doc.createElement("script");
        picker.src = "/__preview/picker.js";
        picker.defer = true;
        picker.dataset.previewPicker = "1";
        // The picker learns its mode by message, so it must be told once it has loaded: the
        // initial message was sent before this script existed.
        picker.onload = () => tellFramePicking();
        doc.body.appendChild(picker);
      }
    } catch {}

    // The guard is re-attached here on purpose: this function is registered on every load.
    // A frame document with no page in it (an unknown route's empty 404) is not a review subject:
    // send the frame back to the app it started from, so the reviewer is never stranded.
    if (!doc.body || doc.body.children.length === 0) {
      const home = new URL(appSrc, location.href);
      home.searchParams.set("__preview_frame", "1");
      if (home.href !== inner.location.href) inner.location.replace(home.href);
      return;
    }
    doc.addEventListener("click", (event) => {
      const link = event.target.closest?.("a[href]");
      if (!link || link.target || link.hasAttribute("download")) return;
      const url = new URL(link.getAttribute("href"), doc.baseURI);
      if (url.origin !== location.origin || url.searchParams.get("__preview_frame") === "1") return;
      event.preventDefault();
      url.searchParams.set("__preview_frame", "1");
      inner.location.assign(url.href);
    }, true);
    doc.addEventListener("submit", (event) => {
      const form = event.target;
      if (!form) return;
      // Only a form that navigates: an explicit method and action. A client-side form (Dioxus
      // server functions) has neither, and must keep its own handler.
      const method = (form.getAttribute("method") || "").toLowerCase();
      const action = form.getAttribute("action");
      if (method !== "get" || !action) return;
      event.preventDefault();
      const url = new URL(action, doc.baseURI);
      new URLSearchParams(new FormData(form)).forEach((value, key) => url.searchParams.set(key, String(value)));
      url.searchParams.set("__preview_frame", "1");
      inner.location.assign(url.href);
    }, true);
  });
  // The frame's clean URL (it keeps `?__preview_frame=1`): the app without the shell. It is the
  // page that was wrapped, not always `/`: `/manage` opens on `/manage`.
  let appSrc = frame.getAttribute("src") ?? "/?__preview_frame=1";
  // The page to return to after a prototype: the server names its path on the frame (`data-path`),
  // because the view name alone does not say which route owns it.
  let pagePath = frame.dataset.path || "/";
  let picked = { id: "", proto: "" };
  // Current run, handled comments out of the way by default.
  //   active = this run, still actionable | open = every run, still actionable
  //   all    = this run, validated and skipped included (archived never)
  let scope = "active";

  const toggle = (el, open) => (el.hidden = !open);
  const isOpen = (el) => !el.hidden;
  const button = (action) => bar.querySelector(`[data-preview-action="${action}"]`);

  // 0078: a prototype declares its states on its body (`data-preview-states`, a JSON list of
  // {key, label}). While the prototype display is active the bar shows one chip per state and sends
  // the chosen key into the frame; the prototype answers with the state it now shows. A prototype
  // that declares none shows no chips, and the bar keeps its height either way.
  const statesBar = document.getElementById("preview-states");
  function buildStates() {
    if (!statesBar) return;
    statesBar.textContent = "";
    const showing = frame.dataset.display === "prototype";
    let states = [];
    if (showing) {
      try {
        states = JSON.parse(frame.contentDocument?.body?.dataset.previewStates ?? "[]");
      } catch {
        states = [];
      }
    }
    for (const state of Array.isArray(states) ? states : []) {
      if (!state || typeof state.key !== "string") continue;
      const chip = document.createElement("button");
      chip.type = "button";
      chip.dataset.stateKey = state.key;
      chip.textContent = String(state.label ?? state.key);
      chip.setAttribute("aria-pressed", "false");
      statesBar.append(chip);
    }
    statesBar.hidden = !showing || statesBar.children.length === 0;
  }
  statesBar?.addEventListener("click", (event) => {
    const key = event.target?.dataset?.stateKey;
    if (!key) return;
    frame.contentWindow?.postMessage({ type: "preview-state", key }, location.origin);
  });

  // Prototype is a toggle; the wrapper never moves, only the frame's src does.
  function showPrototype(show) {
    const toggle = button("prototype");
    if (!toggle) return;
    if (show) {
      // Remember the page the reviewer is actually on: an in-frame Dioxus navigation may have
      // moved away from the load-time appSrc.
      try {
        const live = new URL(frame.contentWindow.location.href);
        live.searchParams.delete("__preview_frame");
        pagePath = `${live.pathname}${live.search}`;
        live.searchParams.set("__preview_frame", "1");
        appSrc = live.href;
        frame.dataset.view = currentView() || view;
        frame.dataset.page = currentPage();
      } catch {}
    }
    toggle.setAttribute("aria-pressed", String(show));
    frame.dataset.display = show ? "prototype" : "app";
    // The raw file, never the app route: no review chrome can appear inside the frame.
    const viewName = show ? frame.dataset.view || view : currentView();
    frame.src = show
      ? `/__preview/prototype/${viewName}?path=${encodeURIComponent(pagePath)}`
      : appSrc;
    resetPicked();
    buildStates();
  }

  // Screen presets size the frame only (the CSS lives in the shell stylesheet). They live in the
  // sidebar; desktop is the default and the one restored when a sidebar render leaves none pressed.
  const SCREEN_LABELS = [["desktop", "Desktop"], ["tablet", "Tablet"], ["mobile", "Mobile"]];
  function setScreen(screen) {
    frame.dataset.screen = screen;
    for (const preset of document.querySelectorAll("[data-screen]")) {
      preset.setAttribute("aria-pressed", String(preset.dataset.screen === screen));
    }
  }

  // Picking happens inside the frame's own document, and only while Inspect is open: with the
  // sidebar closed the frame is the app, and its forms and card must work.
  function tellFramePicking() {
    frame.contentWindow?.postMessage({ type: "preview-pick-mode", on: !panel.hidden }, location.origin);
  }

  // Every frame navigation loads a fresh document, so the mode and the states are re-sent after
  // each one.
  frame.addEventListener("load", () => {
    tellFramePicking();
    buildStates();
  });

  // Inspect is a region: opening it narrows the frame rather than covering it.
  function setInspect(open) {
    toggle(panel, open);
    root.dataset.side = open ? "open" : "closed";
    // The bar must say what the shell is doing: pressed while the sidebar is showing.
    button("inspect").setAttribute("aria-pressed", String(open));
    tellFramePicking();
    if (open) render();
  }

  const statusFor = (code) =>
    ({ 400: "The request was rejected.", 422: "Write a comment first.", 503: "PocketBase is not configured." }[code] ||
      "Could not reach PocketBase.");

  bar.addEventListener("click", (event) => {
    const action = event.target.dataset.previewAction;
    if (!action) return;
    // Only when the view has a prototype: the server leaves the button out otherwise.
    if (action === "prototype") return showPrototype(frame.dataset.display !== "prototype");
    if (action === "inspect") setInspect(!isOpen(panel));
  });

  // Clicks happen inside the frame, a document of its own: its picker posts the selection here.
  // The origin is this page's own, so a page that embeds us cannot drive the sidebar.
  globalThis.addEventListener("message", (event) => {
    if (event.origin === location.origin && event.data?.type === "preview-pick-mode-request") {
      tellFramePicking();
      return;
    }
    if (event.origin !== location.origin || !event.data) return;
    // The prototype document reports the page it was opened for while it is showing.
    if (event.data.type === "preview-frame" && typeof event.data.path === "string") {
      if (frame.dataset.display === "prototype") pagePath = event.data.path;
      return;
    }
    // 0078: the prototype reports which of its states it now shows; the matching chip is pressed.
    if (event.data.type === "preview-state-active") {
      for (const chip of statesBar?.querySelectorAll("[data-state-key]") ?? []) {
        chip.setAttribute("aria-pressed", String(chip.dataset.stateKey === event.data.key));
      }
      return;
    }
    if (event.data.type !== "preview-pick") return;
    selectElement(String(event.data.id ?? ""), String(event.data.proto ?? ""));
  });

  function resetPicked() {
    picked = { id: "", proto: "" };
    const badge = document.getElementById("inspect-picked");
    if (!badge) return;
    badge.dataset.state = "";
    badge.textContent = "Click an element in the page to select it.";
  }

  function selectElement(id, proto) {
    picked = { id, proto };
    const badge = document.getElementById("inspect-picked");
    if (!badge) return;
    badge.dataset.state = "selected";
    badge.textContent = id ? `#${id}` : proto;
    loadFields(id);
  }

  const esc = (s) => String(s).replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

  // Content fields of the picked element (ticket 0062). Preview-only writes; a save is live.
  async function loadFields(anchor) {
    const box = document.getElementById("preview-edit");
    if (!box) return;
    const page = currentPage();
    if (!anchor) {
      box.hidden = true;
      box.innerHTML = "";
      return;
    }
    try {
      const res = await fetch(`/__preview/content?page=${encodeURIComponent(page)}&anchor=${encodeURIComponent(anchor)}`);
      if (!res.ok) {
        box.hidden = true;
        box.innerHTML = "";
        return;
      }
      const { fields } = await res.json();
      // 0066: one labelled block per field - full-width label, control and its own Reset line -
      // with the panel's spacing between blocks. Text is an input, prose a resizable textarea.
      const control = (field) => {
        const id = `edit-${esc(field.key)}`;
        const key = esc(field.key);
        // 0114: a background field is a choice from the registry's options.
        if (field.kind === "background") {
          const options = (field.options || [])
            .map((option) => `<option value="${esc(option.value)}"${option.value === field.value ? " selected" : ""}>${esc(option.label)}</option>`)
            .join("");
          return `<select id="${id}" data-key="${key}">${options}</select>`;
        }
        if (field.kind === "multiline") {
          return `<textarea id="${id}" rows="3" data-key="${key}">${esc(field.value)}</textarea>`;
        }
        const type = field.kind === "url" || field.kind === "email" ? field.kind : "text";
        return `<input id="${id}" type="${type}" value="${esc(field.value)}" data-key="${key}">`;
      };
      const reset = (key) =>
        `<div class="field-actions"><button type="button" class="chip" data-edit-reset="${esc(key)}">Reset</button></div>`;
      const block = (field) =>
        field.kind === "image"
          ? `<div class="field">
              <label for="edit-${esc(field.key)}">${esc(field.label)}</label>
              <img class="art" src="${esc(field.value)}" alt="Current artwork">
              <input type="file" id="edit-${esc(field.key)}" data-upload="${esc(field.key)}" accept="image/png,image/jpeg,image/webp">
              <p class="hint">PNG, JPEG or WebP, up to 5 MB</p>
              ${reset(field.key)}
            </div>`
          : field.kind === "background"
            ? `<div class="field">
                <label for="edit-${esc(field.key)}">${esc(field.label)}</label>
                ${control(field)}
                <input type="file" id="edit-upload-${esc(field.key)}" data-upload="${esc(field.key)}" data-upload-mode="background" accept="image/png,image/jpeg,image/webp">
                <p class="hint">Used when the choice is Image. PNG, JPEG or WebP, up to 5 MB</p>
                ${reset(field.key)}
              </div>`
            : `<div class="field">
                <label for="edit-${esc(field.key)}">${esc(field.label)}</label>
                ${control(field)}
                ${reset(field.key)}
              </div>`;
      box.hidden = false;
      box.innerHTML =
        `<h3>Content</h3><p class="meta">Preview only · saving is live</p>` +
        fields.map(block).join("") +
        `<button type="button" class="save" id="edit-save">Save content</button>
         <p id="edit-status" role="status"></p>`;
      const status = box.querySelector("#edit-status");
      box.querySelector("#edit-save").addEventListener("click", async () => {
        const values = {};
        for (const input of box.querySelectorAll("[data-key]")) values[input.dataset.key] = input.value;
        const res = await fetch("/__preview/content", {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify({ page, values }),
        });
        if (res.ok) {
          status.textContent = "Saved. Reloading the frame…";
          reloadFrame();
        } else {
          status.textContent = `Not saved (${res.status}).`;
        }
      });
      for (const input of box.querySelectorAll("[data-upload]")) {
        input.addEventListener("change", async () => {
          if (!input.files || !input.files[0]) return;
          const form = new FormData();
          form.append("page", frame.dataset.page || "");
          form.append("key", input.dataset.upload);
          form.append("file", input.files[0]);
          const res = await fetch("/__preview/media", { method: "POST", body: form });
          if (res.ok && input.dataset.uploadMode === "background") {
            // 0114: an uploaded image becomes the chosen mode in one step.
            const saved = await fetch("/__preview/content", {
              method: "POST",
              headers: { "content-type": "application/json" },
              body: JSON.stringify({ page, values: { [input.dataset.upload]: "image" } }),
            });
            if (!saved.ok) {
              status.textContent = `Not saved (${saved.status}).`;
              return;
            }
          }
          if (res.ok) {
            status.textContent = "Uploaded. Reloading the frame…";
            reloadFrame();
          } else {
            status.textContent = `Not uploaded (${res.status}).`;
          }
        });
      }
      for (const button of box.querySelectorAll("[data-edit-reset]")) {
        button.addEventListener("click", async () => {
          const res = await fetch("/__preview/content/reset", {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ page, key: button.dataset.editReset }),
          });
          if (res.ok) {
            status.textContent = "Reset. Reloading the frame…";
            reloadFrame();
          } else {
            status.textContent = `Not reset (${res.status}).`;
          }
        });
      }
    } catch {
      box.hidden = true;
    }
  }

  function reloadFrame() {
    setTimeout(() => {
      const frame = document.getElementById("preview-frame");
      if (frame) frame.src = frame.src;
    }, 500);
  }

  async function loadComments() {
    const res = await fetch(`/__preview/comments?view=${encodeURIComponent(currentView())}&scope=${scope}`);
    if (!res.ok) throw new Error(statusFor(res.status));
    return res.json();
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
  // A flow status is a status the sidebar may write; archiving is its own endpoint.
  const FLOW_STATUSES = Object.entries(STATUS_LABELS).filter(([key]) => key !== "archived");
  const patchStatusFor = (code) =>
    ({ 400: "The change was rejected.", 422: "The change was rejected.", 503: "PocketBase is not configured." }[code] ||
      "Could not reach PocketBase.");

  function screenBar() {
    const current = frame.dataset.screen || "desktop";
    const chip = ([value, label]) =>
      `<button type="button" class="chip" data-screen="${value}" aria-pressed="${current === value}">${label}</button>`;
    return `<div class="screens" role="group" aria-label="Frame width">${SCREEN_LABELS.map(chip).join("")}</div>`;
  }

  function filterBar() {
    const chip = (value, label) =>
      `<button type="button" class="chip" data-scope="${value}" aria-pressed="${scope === value}">${label}</button>`;
    return `<div class="chips" role="group" aria-label="Comment scope">${chip("active", "This run")}${chip("open", "Open")}${chip("all", "All")}</div>`;
  }

  async function render() {
    panel.innerHTML = `<p class="meta">Loading comments…</p>`;
    let comments;
    try {
      comments = await loadComments();
    } catch (err) {
      panel.innerHTML = `<p role="alert" class="danger">${esc(err.message)}</p>`;
      return;
    }
    const isOrphaned = (elementId) => {
      if (!elementId) return false;
      try {
        const doc = frame.contentDocument;
        return doc ? !doc.getElementById(elementId) : false;
      } catch {
        return false;
      }
    };
    const list =
      comments
        .map((c) => {
          const orphaned = isOrphaned(c.element_id);
          return `<li class="comment${orphaned ? " orphan" : ""}">
            <p class="meta">${orphaned ? `<span class="orphan-label" title="No element with this id in the current view">orphaned</span> · ` : ""}${esc(c.element_id)} · ${esc(statusLabel(c.status))}${c.ticket ? ` · ticket ${esc(c.ticket)}` : ""}</p>
            <p>${esc(c.body)}</p>
            <div class="comment-controls">
              <label>Status
                <select data-status="${esc(c.id)}">${FLOW_STATUSES.map(
                  ([key, label]) => `<option value="${key}"${key === c.status ? " selected" : ""}>${label}</option>`,
                ).join("")}</select>
              </label>
              <label>Ticket
                <input type="text" data-ticket="${esc(c.id)}" value="${esc(c.ticket)}" inputmode="numeric" maxlength="4" pattern="[0-9]{4}" placeholder="0000" aria-label="Ticket for ${esc(c.element_id)}">
              </label>
              <button type="button" class="chip" data-archive="${esc(c.id)}">Archive</button>
            </div></li>`;
        })
        .join("") ||
      `<li class="meta">${scope === "all" ? "No comments in this run." : "No comments to review."}</li>`;
    panel.innerHTML = `
      <h2>Inspect</h2>
      ${screenBar()}
      <p class="meta">${esc(currentView())} · ${comments.length} ${scope === "all" ? "comment(s)" : "to review"}</p>
      ${filterBar()}
      <div id="inspect-picked" class="picked">Click an element in the page to select it.</div>
      <div id="preview-edit" hidden></div>
      <p id="inspect-root" class="meta"></p>
      <label for="inspect-body" class="meta">Comment</label>
      <textarea id="inspect-body" rows="3"></textarea>
      <button type="button" class="save" id="inspect-save">Save comment</button>
      <p id="inspect-status" role="status"></p>
      <ul id="inspect-list">${list}</ul>`;
    // A pick made before the panel rendered still shows.
    if (picked.id || picked.proto) selectElement(picked.id, picked.proto);
    document.getElementById("inspect-save").addEventListener("click", save);
    loadRun();
    for (const archive of panel.querySelectorAll("[data-archive]")) {
      archive.addEventListener("click", async () => {
        await fetch(`/__preview/comments/${encodeURIComponent(archive.dataset.archive)}/archive`, { method: "POST" });
        render();
      });
    }
    for (const select of panel.querySelectorAll("[data-status]")) {
      select.addEventListener("change", () =>
        update(select.dataset.status, { status: select.value }, "Status updated."),
      );
    }
    for (const input of panel.querySelectorAll("[data-ticket]")) {
      input.addEventListener("change", () =>
        update(input.dataset.ticket, { ticket: input.value.trim() }, "Ticket linked."),
      );
    }
    for (const preset of panel.querySelectorAll("[data-screen]")) {
      preset.addEventListener("click", () => setScreen(preset.dataset.screen));
    }
    for (const chip of panel.querySelectorAll("[data-scope]")) {
      chip.addEventListener("click", () => {
        scope = chip.dataset.scope;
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

  // 0023: the row writes the flow status and the ticket through the preview's own route, which
  // keeps the admin token server-side (the agent uses the same route, not PocketBase directly).
  async function update(id, patch, done) {
    const status = document.getElementById("inspect-status");
    const fail = (message) => {
      status.className = "danger";
      status.textContent = message;
    };
    const res = await fetch(`/__preview/comments/${encodeURIComponent(id)}`, {
      method: "PATCH",
      headers: { "content-type": "application/json" },
      body: JSON.stringify(patch),
    });
    if (!res.ok) return fail(patchStatusFor(res.status));
    await render();
    const now = document.getElementById("inspect-status");
    now.className = "success";
    now.textContent = done;
  }

  async function save() {
    const status = document.getElementById("inspect-status");
    const body = document.getElementById("inspect-body").value.trim();
    const fail = (message) => {
      status.className = "danger";
      status.textContent = message;
    };
    if (!picked.id) return fail("Select an element first.");
    if (!body) return fail("Write a comment first.");
    const res = await fetch("/__preview/comments", {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ view: currentView(), element_id: picked.id, proto_path: picked.proto, body }),
    });
    if (!res.ok) return fail(statusFor(res.status));
    const savedOn = picked.id;
    await render();
    document.getElementById("inspect-picked").dataset.state = "selected";
    document.getElementById("inspect-picked").textContent = `Saved on #${savedOn}`;
    const now = document.getElementById("inspect-status");
    now.className = "success";
    now.textContent = "Comment saved.";
  }
})();
