/// <reference path="../pb_data/types.d.ts" />
// Dev-only review collections: comments left in preview mode on prototype elements.
// Additive: safe to run on an existing database; never drops a collection or a record.
// PocketBase 0.40: `migrate(up, down)` takes the db, and app.save takes an optional name.
migrate((db) => {
  const app = db;
  // Re-running on an existing database must not wipe it: PocketBase reports "no rows"
  // for a collection that is already there, so a miss is told apart from a failure by
  // the message before anything is created.
  try {
    app.findCollectionByNameOrId("prototype_comments");
    return;
  } catch (err) {
    if (String(err).indexOf("no rows") < 0) throw err;
  }
  const comments = new Collection({
    type: "base",
    name: "prototype_comments",
    fields: [
      { name: "view", type: "text", required: true, max: 120 },
      { name: "element_id", type: "text", required: true, max: 120 },
      { name: "proto_path", type: "text", max: 120 },
      { name: "body", type: "text", required: true, max: 4000 },
      {
        name: "status",
        type: "select",
        required: true,
        maxSelect: 1,
        values: ["open", "in-progress", "prototype-ready", "implemented", "validated", "wontfix"],
      },
      { name: "ticket", type: "text", max: 120 },
    ],
    // The app talks to PocketBase server-side with the admin token; browsers never do.
    listRule: null,
    viewRule: null,
    createRule: null,
    updateRule: null,
    deleteRule: null,
  });
  app.save(comments, "prototype_comments");
}, (db) => {
  const app = db;
  try {
    app.delete(app.findCollectionByNameOrId("prototype_comments"));
  } catch (err) {
    // Already absent: nothing to undo.
  }
});
