use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("blocked_ips", |table| {
            table.id();
            table.string("ip_address").unique();
            table
                .foreign_id("blocked_by")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("reason").nullable();
            table.timestamp("expires_at").nullable();
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index("expires_at");
            table.index("is_active");
        })
        .await
}
