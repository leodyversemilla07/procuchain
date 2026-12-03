use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("integrity_audit_logs", |table| {
            table.id();
            table.string("stream");
            table.string("stream_key");
            table.string("txid").nullable();
            table.integer("revision_number").nullable();
            table.string("parent_txid").nullable();
            table.string("violation_type");
            table.string("severity").default("medium");
            table.jsonb("field_differences").nullable();
            table.jsonb("mirror_snapshot").nullable();
            table.jsonb("chain_snapshot").nullable();
            table.string("recovery_status").default("pending");
            table.timestamp("recovered_at").nullable();
            table.jsonb("recovery_result").nullable();
            table.big_integer("record_id").nullable();
            table.string("verification_run_id").nullable();
            table.string("source").default("scheduled");
            table.jsonb("revision_lineage").nullable();
            table.timestamp("created_at");
            table.index("stream_key");
            table.index("violation_type");
            table.index("severity");
            table.index("recovery_status");
            table.index("verification_run_id");
            table.index("created_at");
            table.index("source");
        })
        .await
}
