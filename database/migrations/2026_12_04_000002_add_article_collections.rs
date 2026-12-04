use laravel::db::{self, AnyTransaction};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("collections", |table| {
            table.id();
            table.foreign_id("workspace_id").constrained().cascade_on_delete();
            table.string("slug").length(120);
            table.string("name").length(120);
            table.timestamps();
            table.unique(["workspace_id", "slug"]);
            table.unique(["workspace_id", "id"]);
        })
        .await?;

    tx.schema()
        .alter("articles", |table| {
            table.big_integer("collection_id").nullable();
        })
        .await?;

    db::query!(
        tx,
        "INSERT INTO collections (workspace_id, slug, name, created_at, updated_at)
         SELECT id, 'general', 'General', created_at, updated_at FROM workspaces"
    )
    .insert()
    .await?;

    db::query!(
        tx,
        "UPDATE articles SET collection_id = (
            SELECT collections.id FROM collections
            WHERE collections.workspace_id = articles.workspace_id AND collections.slug = 'general'
        )"
    )
    .update()
    .await?;

    tx.schema()
        .alter("articles", |table| {
            table.big_integer("collection_id").change();
            table
                .foreign(["workspace_id", "collection_id"])
                .references("collections", ["workspace_id", "id"]);
            table.index(["collection_id"]);
        })
        .await
}
