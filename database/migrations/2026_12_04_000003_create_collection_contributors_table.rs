use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("collection_contributors", |table| {
            table.id();
            table.foreign_id("collection_id").constrained().cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.timestamps();
            table.unique(["collection_id", "user_id"]);
            table.index(["user_id", "collection_id"]);
        })
        .await
}
