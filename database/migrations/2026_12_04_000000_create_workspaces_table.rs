use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("workspaces", |table| {
            table.id();
            table.foreign_id("owner_id").unique();
            table.foreign(["owner_id"]).references("users", ["id"]).cascade_on_delete();
            table.string("name").length(120);
            table.timestamps();
        })
        .await
}
