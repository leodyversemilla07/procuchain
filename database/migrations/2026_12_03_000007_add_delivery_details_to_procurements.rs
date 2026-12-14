use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("procurements", |table| {
            table.string("delivery_location").nullable();
            table.date("delivery_date").nullable();
            table.integer("delivery_term_days").nullable();
        })
        .await
}
