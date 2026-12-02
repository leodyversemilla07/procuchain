use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("procurements", |table| {
            table.string("delivery_location").nullable();
            table.date("delivery_date").nullable();
            table.integer("delivery_term_days").nullable();
        })
        .await
}
