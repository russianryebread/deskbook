use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.foreign_id("workspace_id").constrained().cascade_on_delete();
            table.string("title").length(180);
            table.text("body").nullable();
            table.big_integer("edit_version").default(1);
            table.timestamps();
            table.index(["workspace_id", "updated_at", "id"]);
        })
        .await
}
