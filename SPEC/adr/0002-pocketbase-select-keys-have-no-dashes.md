# 0002 - PocketBase select keys carry no dashes, labels live in Rust

Status: accepted (2026-11-02)

## Context

PocketBase 0.40 rejects dashes in select field keys, and the stored key is what filters and the API
match on, while a human reads a label ("In progress").

## Decision

Stored keys are dash-free (`in_progress`, `prototype_ready`, `implementation` style); the label a
reviewer sees comes from `shared::COMMENT_STATUSES` (`(key, label)` pairs).
`DEFAULT_HIDDEN_STATUSES` must list every status except `open`, so a new status without a hidden
default leaks into the "This run" scope.

## Consequences

- Renaming a key or adding a status needs a migration, not a string edit
  (`pocketbase/pb_migrations/1750000100_status_keys_without_dashes.js` is the precedent).
- A field cannot be added to an existing collection in 0.40; 1750000201 rebuilds by copy-and-rename,
  and several `down`s are destructive - never wipe `pb_data` to "fix" a migration.
