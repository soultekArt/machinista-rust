/// <reference path="../pb_data/types.d.ts" />
// Comments belong to a review run (one implementation pass) and can be archived once their
// ticket moves to SPEC/archive/. `run` is a dash-free key; labels live in shared::REVIEW_RUNS.
//
// Why a rename: PocketBase 0.40 cannot add a field to an existing collection from a JS
// migration (every route fails type conversion), and saving under an existing name/id is
// rejected. So the new collection is created, records are copied with their own ids, and only
// then is the old one deleted: a failure before the swap leaves the current schema in place and
// the copy is retried (existing copies are skipped), never re-created twice.
migrate((app) => {
  const current = "prototype_comments";
  const next = "prototype_comments_v2";
  // Already migrated (e.g. a previous mount served this file under another name): nothing to do.
  const already = app.findCollectionByNameOrId(current);
  if (already.fields.find((f) => f.name === "run")) return;
  const previousStatus = already.fields.find((f) => f.name === "status").values;
  const statuses = previousStatus.includes("archived") ? previousStatus : [...previousStatus, "archived"];

  let target;
  try {
    target = app.findCollectionByNameOrId(next);
  } catch (err) {
    if (String(err).indexOf("no rows") < 0) throw err;
    target = new Collection({
      type: "base",
      name: next,
      fields: [
        { name: "view", type: "text", required: true, max: 120 },
        { name: "element_id", type: "text", required: true, max: 120 },
        { name: "proto_path", type: "text", max: 120 },
        { name: "body", type: "text", required: true, max: 4000 },
        { name: "status", type: "select", required: true, maxSelect: 1, values: statuses },
        { name: "ticket", type: "text", max: 120 },
        { name: "run", type: "text", max: 40, pattern: "^[a-z0-9_-]*$" },
      ],
      listRule: null,
      viewRule: null,
      createRule: null,
      updateRule: null,
      deleteRule: null,
    });
    app.save(target);
  }

  for (const source of app.findAllRecords(current)) {
    let copied;
    try {
      copied = app.findRecordById(next, source.id);
    } catch (err) {
      if (String(err).indexOf("no rows") < 0) throw err;
      copied = null;
    }
    if (copied) continue; // already copied by a previous attempt
    const record = new Record(target);
    record.set("id", source.id);
    record.set("view", source.getString("view"));
    record.set("element_id", source.getString("element_id"));
    record.set("proto_path", source.getString("proto_path"));
    record.set("body", source.getString("body"));
    record.set("status", source.getString("status"));
    record.set("ticket", source.getString("ticket"));
    record.set("run", "r001");
    app.save(record);
  }
}, (app) => {
  const target = app.findCollectionByNameOrId("prototype_comments_v2");
  if (target) app.delete(target);
});
