/// <reference path="../pb_data/types.d.ts" />
// Content editing (plan 0055, tickets 0057): the editor identity and the key/value content store.
// Additive: two new collections, no record touched. PocketBase 0.40 cannot add a field to an
// existing collection, which is why the editable fields live in rows, not columns (ADR 0006).
//
// The editor account is NOT created here: create it in PocketBase's admin UI (email + password),
// with signup closed. No credential belongs in the repository.
migrate((app) => {
  const exists = (name) => {
    try {
      app.findCollectionByNameOrId(name);
      return true;
    } catch (err) {
      if (String(err).indexOf("no rows") < 0) throw err;
      return false;
    }
  };

  if (!exists("editors")) {
    const editors = new Collection({
      type: "auth",
      name: "editors",
      fields: [{ name: "name", type: "text", max: 80 }],
      // Management is a superuser task: no public signup and no API management by other editors.
      createRule: null,
      updateRule: null,
      deleteRule: null,
      listRule: null,
      viewRule: null,
      manageRule: null,
    });
    app.save(editors, "editors");
  }

  if (!exists("page_content")) {
    const content = new Collection({
      type: "base",
      name: "page_content",
      fields: [
        { name: "page", type: "text", required: true, max: 40 },
        { name: "key", type: "text", required: true, max: 80 },
        { name: "value", type: "text", max: 2000 },
        {
          name: "asset",
          type: "file",
          maxSelect: 1,
          maxSize: 5242880,
          mimeTypes: ["image/png", "image/jpeg", "image/webp"],
        },
      ],
      indexes: [
        "CREATE UNIQUE INDEX `idx_page_content_page_key` ON `page_content` (`page`, `key`)",
      ],
      // The page is public content; only the editor account writes, through the app's server.
      listRule: "",
      viewRule: "",
      createRule: '@request.auth.collectionName = "editors"',
      updateRule: '@request.auth.collectionName = "editors"',
      deleteRule: '@request.auth.collectionName = "editors"',
    });
    app.save(content, "page_content");
  }
}, (app) => {
  for (const name of ["page_content", "editors"]) {
    try {
      app.delete(app.findCollectionByNameOrId(name));
    } catch (err) {
      // Already absent: nothing to undo.
    }
  }
});
