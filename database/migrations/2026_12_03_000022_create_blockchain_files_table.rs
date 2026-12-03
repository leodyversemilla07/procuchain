use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blockchain_files", |table| {
            table.id();
            table.string("file_key").unique();
            table.string("filename");
            table.string("mime_type");
            table.big_integer("size").default(0);
            table.string("hash");
            table.string("storage_method");
            table.string("data_txid").nullable();
            table.string("data_key").nullable();
            table.string("pr_number").nullable();
            table.string("stage").nullable();
            table.string("document_type").nullable();
            table.string("txid").nullable();
            table.string("data_hash").nullable();
            table.string("blockchain_hash").nullable();
            table.boolean("is_blockchain_verified").default(false);
            table.timestamp("last_verified_at").nullable();
            table.boolean("has_breach").default(false);
            table.jsonb("additional_metadata").nullable();
            table.timestamp("stored_at");
            table.timestamps();
            table.index("pr_number");
            table.index("txid");
            table.index("hash");
        })
        .await
}
