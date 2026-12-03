use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.string("txid").length(128).nullable();
            table.string("data_hash").length(64).nullable();
            table.timestamp("blockchain_synced_at").nullable();
            table
                .foreign_id("user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("action");
            table.string("subject_type").nullable();
            table.string("subject_id").nullable();
            table.jsonb("old_values").nullable();
            table.jsonb("new_values").nullable();
            table.string("ip_address").length(45).nullable();
            table.text("user_agent").nullable();
            table.timestamp("created_at").use_current();
            table.index("action");
            table.index(["user_id", "created_at"]);
            table.index("created_at");
        })
        .await
}
