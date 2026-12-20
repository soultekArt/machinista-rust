//! The translated read-only library page (ticket 0159).
//!
//! Markup and class strings translate `SPEC/html/library.html` into the native server's page;
//! the prototype file is not copied or served. The same `SPEC/assets/library.js` drives tabs,
//! state blocks and the read-only `/api/*` fetches from here.

const V: &str = "20261219";

/// Render the native read-only library page HTML.
pub fn render_page() -> String {
    format!(
        r##"<!DOCTYPE html>
<html lang="en" data-type="software" data-radius="soft" data-buttons="solid" data-motion>
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  <meta name="theme-color" content="#171513">
  <meta name="color-scheme" content="dark">
  <meta name="description" content="Machinista read-only library: browse the local samples, saved projects and presets served by machinista serve.">
  <meta property="og:title" content="Machinista Library">
  <meta property="og:description" content="Read-only browser library for the local Machinista samples, projects and presets.">
  <meta property="og:image" content="/static/probe/mk3-left.png">
  <meta property="og:type" content="website">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="page-type" content="software">
  <meta name="site-kind" content="software">
  <title>Machinista Library</title>
  <link rel="icon" href="/static/icons/favicon.svg" type="image/svg+xml">
  <link rel="stylesheet" href="/static/tailwind.css?v={v}">
  <link rel="stylesheet" href="/static/motion.css?v={v}">
  <script src="/static/library.js" defer></script>
</head>
<body id="library" data-proto="library.root" data-library-api="true" class="mk-page flex min-h-screen flex-col bg-mk-ground text-mk-text antialiased">
  <header id="library-header" data-proto="library.header" class="nav border-b border-mk-line bg-mk-ground">
    <a href="#main-content" class="sr-only focus:not-sr-only focus:absolute focus:left-4 focus:top-4 focus:z-[60] focus:rounded focus:bg-mk-text focus:px-4 focus:py-2 focus:text-sm focus:text-mk-ground">Skip to content</a>
    <div class="mk-wrap wrap flex flex-col gap-5 py-5 md:py-6">
      <div class="flex flex-wrap items-start justify-between gap-4">
        <div class="flex min-w-0 items-start gap-4">
          <a href="#library" class="mt-1 inline-flex min-h-11 items-center transition-opacity hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-mk-accent" aria-label="Machinista Library, back to top">
            <span class="grid size-6 grid-cols-2 gap-0.5" aria-hidden="true">
              <span class="bg-mk-accent"></span><span class="bg-mk-text"></span>
              <span class="bg-mk-text"></span><span class="bg-mk-accent"></span>
            </span>
          </a>
          <div class="min-w-0">
            <p class="mk-enter font-code text-[11px] uppercase tracking-[0.16em] text-mk-muted">Machinista · local files</p>
            <h1 id="library-title" class="mk-enter mk-enter-2 mt-1 text-2xl font-semibold leading-tight tracking-[-0.02em] sm:text-3xl">Read-only library</h1>
            <p class="mk-enter mk-enter-3 mt-2 max-w-[64ch] text-sm leading-6 text-mk-muted">Browse the samples, saved projects and presets in the local library. This view is read-only: open a project with <code class="font-code text-[12px] text-mk-text">machinista run --project</code>.</p>
          </div>
        </div>
        <div class="flex flex-wrap items-center gap-3">
          <span id="library-status" data-proto="library.status" class="mk-chip text-mk-muted"><span class="size-1.5 rounded-full bg-mk-success" aria-hidden="true"></span>READ-ONLY LIBRARY</span>
          <span class="mk-chip text-mk-muted">127.0.0.1</span>
        </div>
      </div>
      <nav id="library-tabs" data-proto="library.tabs" aria-label="Library sections" role="tablist" class="flex flex-wrap items-center gap-1 border-t border-mk-line pt-3">
        <button type="button" role="tab" data-library-tab="samples" aria-selected="true" aria-controls="library-samples" class="mk-btn min-h-11 px-4 text-sm"><span>Samples</span><span data-library-tab-count="samples" class="font-code text-[10px] text-mk-muted"></span></button>
        <button type="button" role="tab" data-library-tab="projects" aria-selected="false" aria-controls="library-projects" class="mk-btn min-h-11 px-4 text-sm"><span>Projects</span><span data-library-tab-count="projects" class="font-code text-[10px] text-mk-muted"></span></button>
        <button type="button" role="tab" data-library-tab="presets" aria-selected="false" aria-controls="library-presets" class="mk-btn min-h-11 px-4 text-sm"><span>Presets</span><span data-library-tab-count="presets" class="font-code text-[10px] text-mk-muted"></span></button>
      </nav>
    </div>
  </header>

  <main id="main-content" data-proto="library.main" class="flex-1">
    <section class="mk-section" aria-label="Library contents">
      <div class="mk-wrap wrap grid grid-cols-1 gap-6 py-6 md:gap-8 md:py-8 min-[950px]:grid-cols-[minmax(0,1fr)_270px]">
        <div class="min-w-0">
          <section id="library-samples" data-proto="library.samples" role="tabpanel" aria-label="Samples" class="card mk-card mk-lift overflow-hidden">
            <div class="flex flex-col gap-4 border-b border-mk-line p-4 sm:flex-row sm:items-center sm:justify-between sm:p-5">
              <div>
                <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">SD CARD · samples</p>
                <h2 class="mt-1 text-xl font-semibold tracking-[-0.01em]">Samples</h2>
              </div>
              <div class="flex flex-wrap items-end gap-2">
                <label class="flex flex-col gap-1 font-code text-[10px] uppercase tracking-[0.14em] text-mk-muted">Source
                  <select data-library-source class="mk-btn min-h-11 cursor-default px-3 text-sm font-sans normal-case tracking-normal" aria-label="Storage source">
                    <option value="sd">SD CARD (read only)</option>
                  </select>
                </label>
                <button type="button" data-library-action="parent" class="mk-btn min-h-11 px-3 text-sm" aria-label="Parent folder">Open parent folder</button>
                <button type="button" data-library-action="refresh-samples" class="mk-btn min-h-11 px-3 text-sm">Reload list</button>
              </div>
            </div>

            <div data-panel-state="populated" hidden>
              <div class="flex flex-wrap items-center justify-between gap-3 border-b border-mk-line px-4 py-3 sm:px-5">
                <nav aria-label="Folder path" data-library-breadcrumb class="flex flex-wrap items-center gap-1 font-code text-[11px] text-mk-muted"><span class="text-mk-text">samples</span></nav>
                <p data-library-count class="font-code text-[11px] text-mk-muted"></p>
              </div>
              <div>
                <table class="w-full border-collapse text-left text-sm">
                  <caption class="sr-only">SD CARD samples in the local library</caption>
                  <thead>
                    <tr class="border-b border-mk-line text-mk-muted">
                      <th scope="col" class="px-4 py-3 font-code text-[10px] font-normal uppercase tracking-[0.14em] sm:px-5">Name</th>
                      <th scope="col" class="px-4 py-3 font-code text-[10px] font-normal uppercase tracking-[0.14em]">Size</th>
                      <th scope="col" class="px-4 py-3 text-right font-code text-[10px] font-normal uppercase tracking-[0.14em] sm:px-5">Actions</th>
                    </tr>
                  </thead>
                  <tbody data-library-rows class="divide-y divide-mk-line/70"></tbody>
                </table>
              </div>
              <div class="border-t border-mk-line bg-mk-ground p-4 sm:p-5">
                <div class="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
                  <div class="min-w-0">
                    <p class="font-code text-[10px] uppercase tracking-[0.14em] text-mk-muted">Browser preview</p>
                    <p data-library-preview-name class="mt-1 text-sm">No sample selected</p>
                  </div>
                  <audio data-library-audio controls preload="none" aria-label="Preview sample" class="w-full rounded focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-mk-accent md:w-80"></audio>
                </div>
              </div>
            </div>

            <div data-panel-state="empty" hidden class="p-8 text-center sm:p-12">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">SD CARD · samples</p>
              <h2 class="mt-2 text-xl font-semibold">This folder is empty</h2>
              <p class="mx-auto mt-3 max-w-[48ch] text-sm leading-6 text-mk-muted">No WAV or MP3 files are stored here. Import a sample into the library with <code class="font-code text-[12px] text-mk-text">machinista import-sample &lt;file&gt;</code>, then reload the list.</p>
            </div>

            <div data-panel-state="loading" class="p-8 sm:p-12" role="status" aria-live="polite">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">SD CARD · samples</p>
              <p class="mt-2 text-lg font-medium">Reading folder…</p>
              <p class="mt-2 text-sm text-mk-muted">Listing samples from the local library.</p>
              <div class="mt-6 h-2 w-full max-w-md overflow-hidden rounded-full border border-mk-line bg-mk-surface" aria-hidden="true"><div class="h-full w-1/2 bg-mk-muted"></div></div>
            </div>

            <div data-panel-state="error" hidden class="p-8 sm:p-12" role="alert">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-danger">Library error</p>
              <h2 class="mt-2 text-xl font-semibold">Could not read this folder</h2>
              <p class="mt-3 max-w-[52ch] text-sm leading-6 text-mk-muted">Check that the library root is readable and that the folder is still available. The read-only server does not change files on disk.</p>
              <button type="button" data-library-action="refresh-samples" class="mk-btn mt-5 min-h-11 px-4 text-sm">Try again</button>
            </div>
          </section>

          <section id="library-projects" data-proto="library.projects" role="tabpanel" aria-label="Projects" class="card mk-card mk-lift overflow-hidden" hidden>
            <div class="flex flex-col gap-4 border-b border-mk-line p-4 sm:flex-row sm:items-center sm:justify-between sm:p-5">
              <div>
                <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">projects/ · saved JSON</p>
                <h2 class="mt-1 text-xl font-semibold tracking-[-0.01em]">Projects</h2>
              </div>
              <button type="button" data-library-action="refresh-projects" class="mk-btn min-h-11 px-3 text-sm">Refresh projects</button>
            </div>

            <div data-panel-state="populated" hidden>
              <p class="border-b border-mk-line px-4 py-3 text-sm leading-6 text-mk-muted sm:px-5">Saved project documents in the local library. Download a JSON copy or open one from the controller session with <code class="font-code text-[12px] text-mk-text">machinista run --project</code>.</p>
              <div>
                <table class="w-full border-collapse text-left text-sm">
                  <caption class="sr-only">Saved projects in the local library</caption>
                  <thead>
                    <tr class="border-b border-mk-line text-mk-muted">
                      <th scope="col" class="px-4 py-3 font-code text-[10px] font-normal uppercase tracking-[0.14em] sm:px-5">Project</th>
                      <th scope="col" class="px-4 py-3 font-code text-[10px] font-normal uppercase tracking-[0.14em]">Saved</th>
                      <th scope="col" class="px-4 py-3 text-right font-code text-[10px] font-normal uppercase tracking-[0.14em] sm:px-5">JSON</th>
                    </tr>
                  </thead>
                  <tbody data-library-rows class="divide-y divide-mk-line/70"></tbody>
                </table>
              </div>
              <div class="border-t border-mk-line px-4 py-3 font-code text-[10px] text-mk-muted sm:px-5"><span data-library-count></span></div>
            </div>

            <div data-panel-state="empty" hidden class="p-8 text-center sm:p-12">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">projects/ · saved JSON</p>
              <h2 class="mt-2 text-xl font-semibold">No saved projects</h2>
              <p class="mx-auto mt-3 max-w-[48ch] text-sm leading-6 text-mk-muted">This library has no project documents in <code class="font-code text-[12px] text-mk-text">projects/</code> yet. Save a project atomically with <code class="font-code text-[12px] text-mk-text">machinista save-project &lt;in&gt; &lt;out&gt;</code>.</p>
            </div>

            <div data-panel-state="loading" hidden class="p-8 sm:p-12" role="status" aria-live="polite">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">projects/ · saved JSON</p>
              <p class="mt-2 text-lg font-medium">Reading projects…</p>
              <p class="mt-2 text-sm text-mk-muted">Checking the saved project documents.</p>
              <div class="mt-6 h-2 w-full max-w-md overflow-hidden rounded-full border border-mk-line bg-mk-surface" aria-hidden="true"><div class="h-full w-1/2 bg-mk-muted"></div></div>
            </div>

            <div data-panel-state="error" hidden class="p-8 sm:p-12" role="alert">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-danger">Library error</p>
              <h2 class="mt-2 text-xl font-semibold">Could not read the project list</h2>
              <p class="mt-3 max-w-[52ch] text-sm leading-6 text-mk-muted">Check that <code class="font-code text-[12px] text-mk-text">projects/</code> is readable. The JSON download links are generated only for valid project files.</p>
              <button type="button" data-library-action="refresh-projects" class="mk-btn mt-5 min-h-11 px-4 text-sm">Try again</button>
            </div>
          </section>

          <section id="library-presets" data-proto="library.presets" role="tabpanel" aria-label="Presets" class="card mk-card mk-lift overflow-hidden" hidden>
            <div class="flex flex-col gap-4 border-b border-mk-line p-4 sm:flex-row sm:items-center sm:justify-between sm:p-5">
              <div>
                <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">presets/ · Sounds &amp; Groups</p>
                <h2 class="mt-1 text-xl font-semibold tracking-[-0.01em]">Presets</h2>
              </div>
              <div class="flex flex-wrap items-end gap-2">
                <label class="flex flex-col gap-1 font-code text-[10px] uppercase tracking-[0.14em] text-mk-muted">Kind
                  <select data-library-preset-kind class="mk-btn min-h-11 cursor-default px-3 text-sm font-sans normal-case tracking-normal" aria-label="Preset kind">
                    <option value="all">All presets</option>
                    <option value="sound">Sounds</option>
                    <option value="group">Groups</option>
                  </select>
                </label>
                <button type="button" data-library-action="refresh-presets" class="mk-btn min-h-11 px-3 text-sm">Refresh presets</button>
              </div>
            </div>

            <div data-panel-state="populated" hidden>
              <div>
                <table class="w-full border-collapse text-left text-sm">
                  <caption class="sr-only">Sound and Group presets in the local library</caption>
                  <thead>
                    <tr class="border-b border-mk-line text-mk-muted">
                      <th scope="col" class="px-4 py-3 font-code text-[10px] font-normal uppercase tracking-[0.14em] sm:px-5">Kind</th>
                      <th scope="col" class="px-4 py-3 font-code text-[10px] font-normal uppercase tracking-[0.14em]">Name &amp; location</th>
                      <th scope="col" class="px-4 py-3 font-code text-[10px] font-normal uppercase tracking-[0.14em]">Size</th>
                      <th scope="col" class="px-4 py-3 text-right font-code text-[10px] font-normal uppercase tracking-[0.14em] sm:px-5">JSON</th>
                    </tr>
                  </thead>
                  <tbody data-library-rows class="divide-y divide-mk-line/70"></tbody>
                </table>
              </div>
              <div class="border-t border-mk-line px-4 py-3 font-code text-[10px] text-mk-muted sm:px-5"><span data-library-count></span></div>
            </div>

            <div data-panel-state="empty" hidden class="p-8 text-center sm:p-12">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">presets/ · Sounds &amp; Groups</p>
              <h2 class="mt-2 text-xl font-semibold">No presets in the library</h2>
              <p class="mx-auto mt-3 max-w-[48ch] text-sm leading-6 text-mk-muted">Sound and Group presets appear here when their <code class="font-code text-[12px] text-mk-text">Preset.json</code> files exist under <code class="font-code text-[12px] text-mk-text">presets/Sounds</code> or <code class="font-code text-[12px] text-mk-text">presets/Groups</code>. Run <code class="font-code text-[12px] text-mk-text">machinista presets</code> to check the library.</p>
            </div>

            <div data-panel-state="loading" hidden class="p-8 sm:p-12" role="status" aria-live="polite">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">presets/ · Sounds &amp; Groups</p>
              <p class="mt-2 text-lg font-medium">Reading presets…</p>
              <p class="mt-2 text-sm text-mk-muted">Checking Sound and Group preset files.</p>
              <div class="mt-6 h-2 w-full max-w-md overflow-hidden rounded-full border border-mk-line bg-mk-surface" aria-hidden="true"><div class="h-full w-1/2 bg-mk-muted"></div></div>
            </div>

            <div data-panel-state="error" hidden class="p-8 sm:p-12" role="alert">
              <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-danger">Library error</p>
              <h2 class="mt-2 text-xl font-semibold">Could not read the preset list</h2>
              <p class="mt-3 max-w-[52ch] text-sm leading-6 text-mk-muted">Check that <code class="font-code text-[12px] text-mk-text">presets/Sounds</code> and <code class="font-code text-[12px] text-mk-text">presets/Groups</code> are readable. Invalid presets are reported in the CLI instead of being shown as downloads.</p>
              <button type="button" data-library-action="refresh-presets" class="mk-btn mt-5 min-h-11 px-4 text-sm">Try again</button>
            </div>
          </section>
        </div>

        <aside aria-label="Library details" class="flex min-w-0 flex-col gap-4">
          <div class="card mk-card p-4 sm:p-5">
            <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">Library root</p>
            <p class="mt-2 break-all font-code text-[12px] leading-5 text-mk-text">$XDG_DATA_HOME/machinista</p>
            <pre class="mt-4 whitespace-pre-wrap rounded border border-mk-line bg-mk-ground p-3 font-code text-[11px] leading-5 text-mk-muted">projects/
samples/
presets/
  Sounds/
  Groups/</pre>
            <p class="mt-3 text-xs leading-5 text-mk-muted">Override with <code class="font-code text-[11px] text-mk-text">--root DIR</code> or <code class="font-code text-[11px] text-mk-text">[library] root</code>.</p>
          </div>
          <div class="card mk-card p-4 sm:p-5">
            <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">Serve local</p>
            <p class="mt-2 text-sm leading-6">Start the read-only server from the binary:</p>
            <pre class="mt-3 whitespace-pre-wrap rounded border border-mk-line bg-mk-ground p-3 font-code text-[11px] text-mk-text">$ machinista serve</pre>
            <p class="mt-3 font-code text-[11px] text-mk-muted">http://127.0.0.1:8080</p>
            <p class="mt-3 text-xs leading-5 text-mk-muted">Loopback only. No recording or storage controls are exposed on this page.</p>
          </div>
          <div class="card mk-card border-mk-line p-4 sm:p-5">
            <p class="font-code text-[10px] uppercase tracking-[0.16em] text-mk-muted">On this page</p>
            <ul class="mt-3 space-y-2 text-xs leading-5 text-mk-muted">
              <li><span class="text-mk-text">Samples</span> · browse folders, preview and download WAV or MP3.</li>
              <li><span class="text-mk-text">Projects</span> · inspect saved project JSON copies.</li>
              <li><span class="text-mk-text">Presets</span> · list Sound and Group preset documents.</li>
            </ul>
          </div>
        </aside>
      </div>
    </section>
  </main>

  <footer id="library-footer" data-proto="library.footer" class="closing border-t border-mk-line">
    <div class="mk-wrap wrap flex flex-col justify-between gap-3 py-5 font-code text-[10px] uppercase tracking-[0.14em] text-mk-muted md:flex-row md:items-center">
      <p>Machinista · read-only library</p>
      <p>loopback 127.0.0.1 · GPL-3.0-or-later</p>
    </div>
  </footer>
</body>
</html>
"##,
        v = V
    )
}
