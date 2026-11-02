/// <reference path="../pb_data/types.d.ts" />
// PocketBase 0.40 rejects dashes in select keys, and keys are label + value. Keys become
// dash-free (`in_progress`); labels keep the human-readable dash (`In progress`).
// Existing records are mapped first, then the option list is rewritten, so no record holds
// a value that is no longer allowed. Collections are plain JS objects here, not PocketBase
// models, so fields are edited through the fields array.
migrate((app) => {
  const collection = app.findCollectionByNameOrId("prototype_comments");
  const field = collection.fields.find((f) => f.name === "status");
  const rename = [
    ["in-progress", "in_progress"],
    ["prototype-ready", "prototype_ready"],
  ];
  for (const record of app.findAllRecords("prototype_comments")) {
    const status = record.get("status");
    const pair = rename.find(([from]) => from === status);
    if (pair) {
      record.set("status", pair[1]);
      app.saveNoValidate(record);
    }
  }
  field.values = field.values.map((value) => value.replace(/-/g, "_"));
  app.save(collection, "prototype_comments");
}, (app) => {
  const collection = app.findCollectionByNameOrId("prototype_comments");
  const field = collection.fields.find((f) => f.name === "status");
  const rename = [
    ["in_progress", "in-progress"],
    ["prototype_ready", "prototype-ready"],
  ];
  for (const record of app.findAllRecords("prototype_comments")) {
    const status = record.get("status");
    const pair = rename.find(([from]) => from === status);
    if (pair) {
      record.set("status", pair[1]);
      app.saveNoValidate(record);
    }
  }
  field.values = field.values.map((value) => value.replace(/_/g, "-"));
  app.save(collection, "prototype_comments");
});
