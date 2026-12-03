use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("push_subscriptions", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .constrained()
                .cascade_on_delete();
            table.string("endpoint").length(500).unique();
            table.string("public_key").nullable();
            table.string("auth_token").nullable();
            table.string("content_encoding").nullable();
            table.timestamps();
        })
        .await
}
