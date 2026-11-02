/// <reference path="../pb_data/types.d.ts" />
// Finishes the rename started by 1750000200 on an existing dev database: drop the original
// `prototype_comments` (its records were copied by 1750000200 and still exist under
// `prototype_comments_v2`) and move the copy into place. Fresh databases already have the new
// schema under `prototype_comments` and never reach the destructive branch.
migrate((app) => {
  let original = null;
  try {
    original = app.findCollectionByNameOrId("prototype_comments");
  } catch (err) {
    if (String(err).indexOf("no rows") < 0) throw err;
  }

  let copied = null;
  try {
    copied = app.findCollectionByNameOrId("prototype_comments_v2");
  } catch (err) {
    if (String(err).indexOf("no rows") < 0) throw err;
  }

  if (!copied) {
    // Fresh database: 1750000200 already produced the final shape.
    return;
  }
  if (original) app.delete(original);
  copied.name = "prototype_comments";
  app.save(copied);
}, (app) => {
  /* the original collection is gone; the copied records stay under prototype_comments */
});
