// Static UI contract: SPEC/html ids and data-proto markers, SPEC/DESIGN.md section 3, the Dioxus
// RSX views, and the committed id baseline (SPEC/ids.json). A rename or removal must be deliberate
// (update DESIGN.md and the baseline in the same change), because prototype ids join comments.
//
//   node scripts/check-ui-contract.mjs           # check
//   node scripts/check-ui-contract.mjs --update  # rewrite SPEC/ids.json from SPEC/html
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..");
const DESIGN = join(ROOT, "SPEC", "DESIGN.md");
const HTML_DIR = join(ROOT, "SPEC", "html");
const BASELINE = join(ROOT, "SPEC", "ids.json");
const UPDATE = process.argv.includes("--update");

const problems = [];
const check = (ok, message) => {
  if (!ok) problems.push(message);
};

const ID = /^[a-z0-9]+(?:-[a-z0-9]+)*$/;
const PROTO = /^[a-z0-9_-]+\.[a-z0-9_.-]+$/;

function parseDesign() {
  const text = readFileSync(DESIGN, "utf8");
  const start = text.indexOf("## 3. Components");
  const end = text.indexOf("## 4.");
  if (start < 0 || end < start) throw new Error("SPEC/DESIGN.md section 3 not found");
  const ids = new Set();
  const protos = new Set();
  for (const line of text.slice(start, end).split("\n")) {
    if (!line.trim().startsWith("|")) continue;
    const cells = line.split("|").slice(1, -1).map((cell) => cell.trim());
    if (cells.length < 3 || cells[0].startsWith("---") || cells[0] === "Prototype id") continue;
    for (const match of cells[0].matchAll(/`([^`]+)`/g)) {
      if (ID.test(match[1])) ids.add(match[1]);
    }
    // Notes in parentheses mention ancestors/h1s, not this row's marker: strip them before reading
    // the backticked data-proto values.
    const markerCell = cells[1].replace(/\([^)]*\)/g, "");
    for (const match of markerCell.matchAll(/`([^`]+)`/g)) {
      if (PROTO.test(match[1])) protos.add(match[1]);
    }
  }
  return { ids, protos };
}

function parsePrototype(file) {
  const html = readFileSync(file, "utf8");
  const ids = [...html.matchAll(/\bid="([^"]+)"/g)].map((match) => match[1]);
  const protos = [...html.matchAll(/\bdata-proto="([^"]+)"/g)].map((match) => match[1]);
  return { html, ids, protos };
}

// Dioxus views translate a prototype; library/probe/controller are native or prototype-only and
// are checked against DESIGN.md only (the Dioxus side is covered by the live prototype check).
const RSX_VIEWS = {
  home: ["crates/web/src/layout.rs", "crates/web/src/pages/home.rs"],
  manage: ["crates/web/src/layout.rs", "crates/web/src/pages/manage.rs"],
};

const design = parseDesign();
const files = readdirSync(HTML_DIR)
  .filter((name) => name.endsWith(".html"))
  .sort();
const prototypes = {};
const allHtmlIds = new Set();
const allProtos = new Set();

for (const name of files) {
  const view = name.replace(/\.html$/, "");
  const { html, ids, protos } = parsePrototype(join(HTML_DIR, name));
  prototypes[view] = { ids, protos };

  for (const id of ids) {
    allHtmlIds.add(id);
    check(ID.test(id), `${name}: id "${id}" is not kebab-case`);
    if (!design.ids.has(id) && !(view === "manage" && (id.startsWith("manage-") || id === "header-signout"))) {
      problems.push(`${name}: id "${id}" has no row in SPEC/DESIGN.md section 3`);
    }
  }
  for (const proto of protos) {
    allProtos.add(proto);
    check(PROTO.test(proto), `${name}: data-proto "${proto}" has an invalid name`);
    check(design.protos.has(proto), `${name}: data-proto "${proto}" has no row in SPEC/DESIGN.md section 3`);
  }
  for (const key of ["ids", "protos"]) {
    const seen = new Set();
    for (const value of prototypes[view][key]) {
      if (seen.has(value)) problems.push(`${name}: duplicate ${key === "ids" ? "id" : "data-proto"} "${value}" within the document`);
      seen.add(value);
    }
  }

  // Dioxus views: every prototype marker and id must exist in the matching Rust sources, with
  // dynamic `manage-*` ids matched by their static prefix.
  const rustFiles = RSX_VIEWS[view];
  if (rustFiles) {
    const rust = rustFiles.map((file) => readFileSync(join(ROOT, file), "utf8")).join("\n");
    const rustProtos = new Set([...rust.matchAll(/"data-proto":\s*"([^"]+)"/g)].map((match) => match[1]));
    for (const proto of protos) {
      check(rustProtos.has(proto), `${view}: data-proto "${proto}" is missing from ${rustFiles.join(" + ")}`);
    }
    const rustIds = [...rust.matchAll(/\bid:\s*"([^"]+)"/g)].map((match) => match[1]);
    const staticIds = new Set(rustIds.filter((id) => !id.includes("{")));
    const prefixes = rustIds
      .filter((id) => id.includes("{"))
      .map((id) => id.slice(0, id.indexOf("{")));
    for (const id of ids) {
      const matched = staticIds.has(id) || prefixes.some((prefix) => prefix.length > 0 && id.startsWith(prefix));
      check(matched, `${view}: prototype id "${id}" is missing from ${rustFiles.join(" + ")}`);
    }
  }

  // Dynamic markers (manage setup/editor are switched on by prototype JS) still count as present
  // in the prototype file, but keep the DESIGN row honest.
  for (const proto of design.protos) {
    const present = files.some((file) => readFileSync(join(HTML_DIR, file), "utf8").includes(`"${proto}"`));
    if (!present) problems.push(`SPEC/DESIGN.md: data-proto "${proto}" does not exist in any SPEC/html prototype`);
  }
}

for (const id of design.ids) {
  if (!allHtmlIds.has(id)) problems.push(`SPEC/DESIGN.md: id "${id}" does not exist in any SPEC/html prototype`);
}

// Baseline check: exact id and data-proto sequences per prototype. Regenerate only on purpose.
const baseline = Object.fromEntries(
  Object.entries(prototypes)
    .sort(([a], [b]) => a.localeCompare(b))
    .map(([view, { ids, protos }]) => [view, { ids, protos }]),
);
if (UPDATE) {
  writeFileSync(BASELINE, `${JSON.stringify({ views: baseline }, null, 2)}\n`);
  console.log(`updated ${BASELINE} (${files.length} views)`);
} else if (!existsSync(BASELINE)) {
  problems.push("SPEC/ids.json is missing; run: node scripts/check-ui-contract.mjs --update");
} else {
  const recorded = JSON.parse(readFileSync(BASELINE, "utf8")).views;
  const views = new Set([...Object.keys(recorded ?? {}), ...Object.keys(baseline)]);
  for (const view of [...views].sort()) {
    const old = recorded?.[view];
    const now = baseline[view];
    if (!old) {
      problems.push(`SPEC/ids.json: new prototype "${view}" is not in the baseline`);
      continue;
    }
    if (!now) {
      problems.push(`SPEC/ids.json: prototype "${view}" is in the baseline but SPEC/html/${view}.html is gone`);
      continue;
    }
    for (const key of ["ids", "protos"]) {
      const removed = old[key].filter((value) => !now[key].includes(value));
      const added = now[key].filter((value) => !old[key].includes(value));
      if (removed.length || added.length) {
        problems.push(
          `SPEC/ids.json/${view}.${key} changed: removed [${removed.join(", ")}], added [${added.join(", ")}]` +
            " (update SPEC/DESIGN.md and the baseline deliberately)",
        );
      } else if (JSON.stringify(old[key]) !== JSON.stringify(now[key])) {
        problems.push(`SPEC/ids.json/${view}.${key} order changed (marker order is the prototype/app contract)`);
      }
    }
  }
}

if (problems.length > 0) {
  console.error("FAIL UI contract:");
  for (const problem of problems) console.error(`  - ${problem}`);
  process.exit(1);
}
console.log(`UI contract: ok (${files.length} prototypes, ${allHtmlIds.size} ids, ${allProtos.size} data-proto markers)`);
