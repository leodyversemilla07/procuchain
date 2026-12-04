use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for table_name in [
        "procurements",
        "procurement_stages",
        "procurement_documents",
        "procurement_events",
        "procurement_document_corrections",
        "procurement_metadata_corrections",
    ] {
        tx.schema()
            .alter(table_name, |table| {
                table.string("data_hash").length(64).nullable();
                table.string("blockchain_hash").length(64).nullable();
                table.timestamp("last_verified_at").nullable();
            })
            .await?;
    }

    tx.schema()
        .alter("procurement_document_corrections", |table| {
            table.boolean("is_blockchain_verified").default(false);
            table.boolean("has_breach").default(false);
        })
        .await
}
