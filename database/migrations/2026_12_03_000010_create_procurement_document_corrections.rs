use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("procurement_document_corrections", |table| {
            table.id();
            table.foreign_id("procurement_id").constrained().cascade_on_delete();
            table.string("correction_type");
            table.string("action");
            table.text("reason");
            table.string("original_txid");
            table.string("original_document_hash");
            table.string("corrected_by");
            table.string("user_address").nullable();
            table.string("txid").nullable();
            table.json("corrected_metadata").nullable();
            table.string("blockchain_write_status").default("pending");
            table.text("blockchain_write_error").nullable();
            table.string("job_id").nullable().unique();
            table.timestamp("corrected_at");
            table.timestamps();
            table.index(["procurement_id", "corrected_at"]);
            table.index("original_txid");
        })
        .await
}
