use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("procurement_archives", |table| {
            table.id();
            table.foreign_id("procurement_id").constrained().cascade_on_delete();
            table.string("action").length(50);
            table.text("reason").nullable();
            table.string("user_address").length(128).nullable();
            table.big_integer("user_id").nullable();
            table.string("txid").length(128).nullable();
            table.string("data_hash").length(64).nullable();
            table.string("blockchain_hash").length(64).nullable();
            table.boolean("is_blockchain_verified").default(false);
            table.timestamp("last_verified_at").nullable();
            table.boolean("has_breach").default(false);
            table.timestamp("archived_at");
            table.timestamps();
            table.index(["procurement_id", "action"]);
            table.index("txid");
            table.index("archived_at");
        })
        .await
}
