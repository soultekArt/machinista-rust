// Shared library page behaviour (prototype + native server).
// In the static prototype (no data-library-api) it only switches tabs and preview states
// with sample data and never touches the network. With data-library-api="true" it reads the
// same-origin read-only /api/* endpoints served by `machinista serve`.
(() => {
  const body = document.body;
  const apiMode = body.dataset.libraryApi === "true";
  const tabs = [...document.querySelectorAll("[data-library-tab]")];
  const panels = new Map(
    tabs.map((tab) => [tab.dataset.libraryTab, document.getElementById(tab.getAttribute("aria-controls"))]),
  );
  const states = apiMode
    ? ["populated", "empty", "loading", "error"]
    : (() => {
        try {
          return JSON.parse(body.dataset.previewStates ?? "[]").map((state) => state.key);
        } catch {
          return [];
        }
      })();

  const announce = (key) => {
    if (apiMode) return;
    try {
      parent.postMessage({ type: "preview-state-active", key }, location.origin);
    } catch {}
  };

  const applyState = (state) => {
    if (!states.includes(state)) return;
    for (const panel of panels.values()) {
      if (!panel) continue;
      for (const block of panel.querySelectorAll("[data-panel-state]")) {
        block.hidden = block.dataset.panelState !== state;
      }
    }
    announce(state);
  };

  const selectTab = (name) => {
    for (const tab of tabs) {
      const selected = tab.dataset.libraryTab === name;
      tab.setAttribute("aria-selected", String(selected));
      tab.classList.toggle("border-mk-accent", selected);
      tab.classList.toggle("text-mk-text", selected);
      tab.classList.toggle("text-mk-muted", !selected);
    }
    for (const [key, panel] of panels) {
      if (panel) panel.hidden = key !== name;
    }
  };

  for (const tab of tabs) {
    tab.addEventListener("click", () => {
      selectTab(tab.dataset.libraryTab);
      if (apiMode) loadTab(tab.dataset.libraryTab);
    });
    tab.addEventListener("keydown", (event) => {
      if (!["ArrowLeft", "ArrowRight"].includes(event.key)) return;
      event.preventDefault();
      const index = tabs.indexOf(tab);
      const next = tabs[(index + (event.key === "ArrowRight" ? 1 : -1) + tabs.length) % tabs.length];
      selectTab(next.dataset.libraryTab);
      next.focus();
      if (apiMode) loadTab(next.dataset.libraryTab);
    });
  }

  if (!apiMode) {
    addEventListener("message", (event) => {
      if (event.origin !== location.origin || event.data?.type !== "preview-state") return;
      const key = String(event.data.key ?? "");
      if (states.includes(key)) applyState(key);
    });
    const query = new URLSearchParams(location.search);
    const requestedTab = query.get("tab");
    if (requestedTab && panels.has(requestedTab)) selectTab(requestedTab);
    selectTab(requestedTab && panels.has(requestedTab) ? requestedTab : "samples");
    const requestedState = query.get("state");
    applyState(states.includes(requestedState) ? requestedState : "populated");
    return;
  }

  // ── Native read-only API mode ─────────────────────────────────────────────
  const $ = (selector, root = document) => root.querySelector(selector);
  const make = (tag, className, text) => {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  };
  const panel = (name) => document.getElementById(`library-${name}`);
  const rowsOf = (name) => $(`#library-${name} [data-library-rows]`);
  const countOf = (name) => $(`#library-${name} [data-library-count]`);
  const setCount = (name, text) => {
    const node = countOf(name);
    if (node) node.textContent = text;
  };
  const setTabCount = (name, text) => {
    const node = document.querySelector(`[data-library-tab-count="${name}"]`);
    if (node) node.textContent = text;
  };
  const setState = (name, state) => {
    const root = panel(name);
    if (!root) return;
    for (const block of root.querySelectorAll("[data-panel-state]")) {
      block.hidden = block.dataset.panelState !== state;
    }
  };
  const formatSize = (bytes) => {
    if (!bytes) return "—";
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${Math.round(bytes / 1024)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  };
  const formatTime = (seconds) => {
    if (!seconds) return "—";
    const date = new Date(seconds * 1000);
    const pad = (value) => String(value).padStart(2, "0");
    return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())} ${pad(date.getHours())}:${pad(date.getMinutes())}`;
  };
  const api = async (url) => {
    const response = await fetch(url, { headers: { Accept: "application/json" } });
    const value = await response.json().catch(() => ({}));
    if (!response.ok) throw new Error(value.error || `Request failed (${response.status})`);
    return value;
  };
  const encodePath = (path) => encodeURIComponent(path);

  let samplePath = "";
  const samplePathFor = (name) => (samplePath ? `${samplePath}/${name}` : name);
  const updateBreadcrumb = (path) => {
    const breadcrumb = $("[data-library-breadcrumb]", panel("samples"));
    if (!breadcrumb) return;
    breadcrumb.replaceChildren();
    const parts = path ? path.split("/") : [];
    breadcrumb.append(make("span", "text-mk-text", "samples"));
    for (const part of parts) {
      breadcrumb.append(make("span", "", "/"));
      breadcrumb.append(make("span", "", part));
    }
  };

  const renderSamples = (data) => {
    const tbody = rowsOf("samples");
    if (!tbody) return;
    tbody.replaceChildren();
    for (const entry of data.entries) {
      const row = make("tr", "hover:bg-mk-surface/60");
      row.dataset.sample = "true";
      const nameCell = make("td", "px-4 py-2.5 sm:px-5");
      if (entry.folder) {
        const kind = make("span", "mr-2 font-code text-[10px] text-mk-muted", "DIR");
        const open = make("button", "mk-link inline-flex min-h-11 items-center text-left text-sm", entry.name);
        open.type = "button";
        open.dataset.libraryAction = "open-folder";
        open.dataset.path = samplePathFor(entry.name);
        nameCell.append(kind, open);
      } else {
        const ext = entry.name.toLowerCase().endsWith(".mp3") ? "MP3" : "WAV";
        const kind = make("span", "mr-2 font-code text-[10px] text-mk-muted", ext);
        nameCell.append(kind, make("span", "text-sm", entry.name));
      }
      const sizeCell = make("td", "whitespace-nowrap px-4 py-2.5 font-code text-[11px] tabular-nums text-mk-muted", entry.folder ? "—" : formatSize(entry.size));
      const actionCell = make("td", "px-4 py-2.5 sm:px-5");
      if (entry.folder) {
        const open = make("button", "mk-btn min-h-11 px-3 text-xs", "Open folder");
        open.type = "button";
        open.dataset.libraryAction = "open-folder";
        open.dataset.path = samplePathFor(entry.name);
        actionCell.className = "px-4 py-2.5 text-right sm:px-5";
        actionCell.append(open);
      } else {
        const actions = make("div", "flex flex-col justify-end gap-1 sm:flex-row sm:gap-2");
        const path = samplePathFor(entry.name);
        const play = make("button", "mk-btn min-h-11 px-2 text-xs sm:px-3", "Play sample");
        play.type = "button";
        play.dataset.libraryAction = "preview";
        play.dataset.path = path;
        play.dataset.name = entry.name;
        const link = make("a", "mk-btn min-h-11 px-2 text-xs sm:px-3", entry.name.toLowerCase().endsWith(".mp3") ? "Get MP3" : "Get WAV");
        link.href = `/api/file?path=${encodePath(path)}&download=1`;
        link.setAttribute("download", entry.name);
        actions.append(play, link);
        actionCell.append(actions);
      }
      row.append(nameCell, sizeCell, actionCell);
      tbody.append(row);
    }
    const folders = data.entries.filter((entry) => entry.folder).length;
    const files = data.entries.length - folders;
    setCount("samples", `${folders} folder${folders === 1 ? "" : "s"} · ${files} file${files === 1 ? "" : "s"}`);
    setTabCount("samples", String(data.entries.length));
    updateBreadcrumb(samplePath);
    setState("samples", data.entries.length ? "populated" : "empty");
  };

  const loadSamples = async (path) => {
    samplePath = path || "";
    setState("samples", "loading");
    try {
      const data = await api(`/api/list?source=sd&path=${encodePath(samplePath)}`);
      renderSamples(data);
    } catch {
      setState("samples", "error");
    }
  };

  const renderProjects = (data) => {
    const tbody = rowsOf("projects");
    if (!tbody) return;
    tbody.replaceChildren();
    for (const entry of data.projects) {
      const row = make("tr", "hover:bg-mk-surface/60");
      const nameCell = make("td", "px-4 py-3 sm:px-5");
      const title = make("div", "flex flex-wrap items-center gap-2");
      title.append(make("span", "font-medium", entry.name));
      if (entry.current) title.append(make("span", "mk-chip text-mk-success", "Current"));
      nameCell.append(title, make("p", "mt-1 font-code text-[10px] text-mk-muted", `projects/${entry.id}`));
      const saved = make("td", "whitespace-nowrap px-4 py-3 font-code text-[11px] tabular-nums text-mk-muted", `${formatTime(entry.modified)} · ${formatSize(entry.size)}`);
      const actionCell = make("td", "px-4 py-3 text-right sm:px-5");
      const link = make("a", "mk-btn min-h-11 px-3 text-xs", "Download JSON");
      link.href = `/api/projects/file?id=${encodePath(entry.id)}&format=json`;
      link.setAttribute("download", `${entry.name}.json`);
      actionCell.append(link);
      row.append(nameCell, saved, actionCell);
      tbody.append(row);
    }
    setCount("projects", `${data.projects.length} saved project${data.projects.length === 1 ? "" : "s"}`);
    setTabCount("projects", String(data.projects.length));
    setState("projects", data.projects.length ? "populated" : "empty");
  };

  const loadProjects = async () => {
    setState("projects", "loading");
    try {
      renderProjects(await api("/api/projects"));
    } catch {
      setState("projects", "error");
    }
  };

  const renderPresets = (data) => {
    const tbody = rowsOf("presets");
    if (!tbody) return;
    tbody.replaceChildren();
    for (const entry of data.presets) {
      const row = make("tr", "hover:bg-mk-surface/60");
      const kindCell = make("td", "px-4 py-3 sm:px-5");
      kindCell.append(make("span", "mk-chip text-mk-muted", entry.kind));
      const nameCell = make("td", "px-4 py-3");
      nameCell.append(make("span", "font-medium", entry.name), make("p", "mt-1 font-code text-[10px] text-mk-muted", entry.id));
      const sizeCell = make("td", "whitespace-nowrap px-4 py-3 font-code text-[11px] tabular-nums text-mk-muted", formatSize(entry.size));
      const actionCell = make("td", "px-4 py-3 text-right sm:px-5");
      const link = make("a", "mk-btn min-h-11 px-3 text-xs", "Download JSON");
      link.href = `/api/presets/file?id=${encodePath(entry.id)}`;
      link.setAttribute("download", `${entry.name}.json`);
      actionCell.append(link);
      row.append(kindCell, nameCell, sizeCell, actionCell);
      tbody.append(row);
    }
    setCount("presets", `${data.presets.length} preset${data.presets.length === 1 ? "" : "s"}`);
    setTabCount("presets", String(data.presets.length));
    setState("presets", data.presets.length ? "populated" : "empty");
  };

  const loadPresets = async () => {
    const kindSelect = $("[data-library-preset-kind]");
    const kind = kindSelect ? kindSelect.value : "all";
    setState("presets", "loading");
    try {
      renderPresets(await api(`/api/presets?kind=${encodePath(kind)}`));
    } catch {
      setState("presets", "error");
    }
  };

  const loadTab = (name) => {
    if (name === "samples") loadSamples(samplePath);
    else if (name === "projects") loadProjects();
    else if (name === "presets") loadPresets();
  };

  document.addEventListener("click", (event) => {
    const target = event.target.closest("[data-library-action]");
    if (!target) return;
    const action = target.dataset.libraryAction;
    if (action === "open-folder") loadSamples(target.dataset.path || "");
    else if (action === "parent") {
      if (!samplePath) return;
      const parent = samplePath.includes("/") ? samplePath.slice(0, samplePath.lastIndexOf("/")) : "";
      loadSamples(parent);
    } else if (action === "refresh-samples") loadSamples(samplePath);
    else if (action === "refresh-projects") loadProjects();
    else if (action === "refresh-presets") loadPresets();
    else if (action === "preview") {
      const audio = $("[data-library-audio]", panel("samples"));
      const label = $("[data-library-preview-name]", panel("samples"));
      if (audio) audio.src = `/api/file?path=${encodePath(target.dataset.path || "")}`;
      if (label) label.textContent = target.dataset.name || "";
    }
  });

  document.addEventListener("change", (event) => {
    const select = event.target.closest("[data-library-preset-kind]");
    if (select) loadPresets();
  });

  document.addEventListener("keydown", (event) => {
    if (event.key !== "Enter" && event.key !== " ") return;
    const target = event.target.closest("tr[data-library-action]");
    if (target) target.click();
  });

  // Initial load: both API endpoints populate the state blocks. The page starts in loading.
  const query = new URLSearchParams(location.search);
  const requestedTab = query.get("tab");
  if (requestedTab && panels.has(requestedTab)) selectTab(requestedTab);
  else selectTab("samples");
  loadSamples("");
  loadProjects();
  loadPresets();
  document.documentElement.classList.add("m-enter");
  setTimeout(() => document.documentElement.classList.add("m-enter-done"), 700);
})();
