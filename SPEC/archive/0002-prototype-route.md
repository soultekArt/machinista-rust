# 0002 - Prototype route (preview only)

Status: done
Blocked by: 0001
Blocks: 0003

## Scope

- `GET /__preview/prototype/<name>` serves `SPEC/html/<name>.html` when `SPEC_HTML_DIR` (default `SPEC/html`) contains the file.
- Whitelist name characters (`[a-z0-9_-]`); reject traversal; 404 outside preview feature.

## Acceptance

- Route test with a temp dir: serves file, 404s on `../`, 404s on unknown.

## Outcome (2026-11-02)

- `GET /__preview/prototype/<name>` in `src/routes/preview/mod.rs`, reads `SPEC_HTML_DIR` (default `SPEC/html`).
- `is_safe_name` allows only `[a-z0-9_-]` up to 64 chars before any file access; tests cover traversal, uppercase and unknown names (404).
- Without the feature the route does not exist at all.
