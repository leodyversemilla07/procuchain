use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    let has_legacy_index = tx.schema().has_index("jobs", "jobs_queue_index").await?;
    let has_ordered_index = tx.schema().has_index("jobs", ["queue", "id"]).await?;

    if has_legacy_index {
        tx.schema()
            .alter("jobs", |table| {
                table.drop_index("jobs_queue_index");
            })
            .await?;
    }

    if !has_ordered_index {
        tx.schema()
            .alter("jobs", |table| {
                table.index(["queue", "id"]);
            })
            .await?;
    }

    Ok(())
}
