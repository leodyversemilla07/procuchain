use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("procurement_stages", |table| {
            table.id();
            table.foreign_id("procurement_id").constrained().cascade_on_delete();
            table.string("stage");
            table.string("status");
            table.string("previous_status").nullable();
            table.timestamp("entered_at");
            table.timestamp("completed_at").nullable();
            table.string("user_address").nullable();
            table.string("user_name").nullable();
            table.jsonb("metadata").nullable();
            table.string("txid").nullable();
            table.boolean("is_blockchain_verified").default(false);
            table.boolean("has_breach").default(false);
            table.timestamps();
            table.index(["procurement_id", "stage"]);
            table.index(["procurement_id", "entered_at"]);
        })
        .await
}
