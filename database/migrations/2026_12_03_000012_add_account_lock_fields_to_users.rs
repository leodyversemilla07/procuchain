use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("account_locked").default(false);
            table.timestamp("locked_at").nullable();
            table.timestamp("lock_expires_at").nullable();
            table.integer("failed_login_attempts").default(0);
            table.timestamp("last_failed_login_at").nullable();
            table.string("locked_reason").nullable();
        })
        .await
}
