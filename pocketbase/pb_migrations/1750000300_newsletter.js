/// <reference path="../pb_data/types.d.ts" />
// Newsletter list (ticket 0024): the worked HTMX -> PocketBase write. Additive and idempotent.
//
// Least privilege: anyone may CREATE a subscription (the form posts through the app, which has no
// credential of its own for this), nobody may list, view, update or delete one through the API.
// Reading the list is a superuser task in the dashboard.
migrate((app) => {
  try {
    app.findCollectionByNameOrId("newsletter");
    return;
  } catch (err) {
    if (String(err).indexOf("no rows") < 0) throw err;
  }
  const newsletter = new Collection({
    type: "base",
    name: "newsletter",
    fields: [
      { name: "email", type: "email", required: true, exceptDomains: [], onlyDomains: [] },
      { name: "consent", type: "bool", required: true },
      { name: "consent_at", type: "date" },
      { name: "source", type: "text", max: 40 },
    ],
    indexes: [
      // One row per address: a repeat subscription is a validation error, not a second record.
      "CREATE UNIQUE INDEX `idx_newsletter_email` ON `newsletter` (`email`)",
    ],
    listRule: null,
    viewRule: null,
    createRule: "",
    updateRule: null,
    deleteRule: null,
  });
  app.save(newsletter, "newsletter");
}, (app) => {
  try {
    app.delete(app.findCollectionByNameOrId("newsletter"));
  } catch (err) {
    // Already absent: nothing to undo.
  }
});
