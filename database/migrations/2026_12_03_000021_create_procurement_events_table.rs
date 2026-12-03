use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("procurement_events", |table| {
            table.id();
            table.foreign_id("procurement_id").constrained().cascade_on_delete();
            table.string("event_type");
            table.string("category");
            table.string("severity");
            table.text("details");
            table.string("stage");
            table.integer("document_count").default(0);
            table.string("user_address").nullable();
            table.string("user_name").nullable();
            table.string("txid").nullable();
            table.boolean("is_blockchain_verified").default(false);
            table.boolean("has_breach").default(false);
            table.jsonb("metadata").nullable();
            table.timestamp("occurred_at");
            table.timestamps();
            table.index(["procurement_id", "occurred_at"]);
            table.index("txid");
        })
        .await
}
