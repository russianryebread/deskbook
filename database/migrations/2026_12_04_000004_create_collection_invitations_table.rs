use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("collection_invitations", |table| {
            table.id();
            table.foreign_id("collection_id").constrained().cascade_on_delete();
            table.string("email");
            table.string("token_digest").length(64);
            table.timestamp("expires_at");
            table.timestamps();
            table.unique(["collection_id", "email"]);
        })
        .await
}
