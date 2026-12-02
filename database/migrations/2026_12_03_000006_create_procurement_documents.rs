use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("procurement_documents", |table| {
            table.id();
            table.foreign_id("procurement_id").constrained().cascade_on_delete();
            table.string("document_type");
            table.string("stage");
            table.string("filename");
            table.string("file_key");
            table.string("storage_path");
            table.string("mime_type").nullable();
            table.big_integer("file_size").default(0);
            table.string("hash");
            table.text("description").nullable();
            table.string("uploaded_by");
            table.string("user_address").nullable();
            table.string("txid").nullable();
            table.string("blockchain_write_status").default("pending");
            table.text("blockchain_write_error").nullable();
            table.string("job_id").nullable().unique();
            table.boolean("is_blockchain_verified").default(false);
            table.boolean("has_breach").default(false);
            table.boolean("is_active").default(true);
            table.timestamp("uploaded_at");
            table.timestamps();
            table.index(["procurement_id", "document_type"]);
            table.index(["procurement_id", "stage"]);
            table.index("file_key");
            table.index("blockchain_write_status");
        })
        .await
}
