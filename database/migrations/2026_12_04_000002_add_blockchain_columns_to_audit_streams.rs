use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for table_name in [
        "document_views",
        "procurement_workflow_configs",
        "stage_document_configs",
        "user_login_logs",
    ] {
        tx.schema()
            .alter(table_name, |table| {
                table.string("txid").length(128).nullable();
                table.string("data_hash").length(64).nullable();
                table.timestamp("blockchain_synced_at").nullable();
            })
            .await?;
    }

    Ok(())
}
