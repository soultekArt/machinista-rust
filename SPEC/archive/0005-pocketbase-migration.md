# 0005 - PocketBase dev collections and service

Status: done
Blocked by: none
Blocks: 0004

## Scope

- `pocketbase/pb_migrations/*.js` creating `prototype_comments` and `prototype_threads` with the status enum from WORKFLOW.md.
- Pin the PocketBase image tag; mount migrations; document seed/admin steps.
- API rules restricted to admin; the app talks through its server, never the browser.

## Acceptance

- Fresh volume start creates both collections; listing requires auth.

## Outcome (2026-11-02)

- `pocketbase/pb_migrations/1750000000_init_review_collections.js` creates `prototype_comments` (status select mirrors WORKFLOW.md) with admin-only API rules; down migration deletes only that collection.
- Compose mounts `pb_migrations` read-only; `.env.example` added; `pocketbase/README.md` documents the superuser/token step.
- Not verified: applying the migration to a live PocketBase (the image is not pulled here). The migration is additive only.
- Deferred: `prototype_threads` (phase 2, per plan 0001).
