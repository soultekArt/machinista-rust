# PocketBase (review phase)

`pb_migrations/` is applied automatically when the `pocketbase` service starts.

- `prototype_comments` - comments left in preview mode: `view`, `element_id`, `proto_path`, `body`, `status`, optional `ticket`.
- API rules are admin-only. The Rust server calls PocketBase with `POCKETBASE_ADMIN_TOKEN`; the browser never holds it.
- The superuser is created automatically from `PB_ADMIN_EMAIL` / `PB_ADMIN_PASSWORD` (dev defaults in compose). Manual alternative: `podman-compose exec pocketbase pocketbase superuser upsert <email> <password>`, then copy an admin token into `.env` as `POCKETBASE_ADMIN_TOKEN`.
- Every comment carries a `run` (one implementation pass, `shared::REVIEW_RUNS`); the preview only lists the current run, older runs are archived with their ticket in `SPEC/archive`.
- Statuses follow `SPEC/WORKFLOW.md`: keys are dash-free (`open`, `in_progress`, `prototype_ready`, `implemented`, `validated`, `wontfix`) because 0.40 rejects dashes in select keys; labels keep the dashes and live in `shared::COMMENT_STATUSES`. Migration `1750000100` migrates existing records.
- Do not delete `pb_data` to "fix" a migration; change the migration instead.
