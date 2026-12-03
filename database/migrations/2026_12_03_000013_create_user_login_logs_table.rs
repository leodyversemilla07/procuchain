use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_login_logs", |table| {
            table.id();
            table
                .foreign_id("user_id")
                .nullable()
                .references("users")
                .null_on_delete();
            table.string("ip_address").length(45);
            table.text("user_agent").nullable();
            table.string("device_type").nullable();
            table.string("browser").nullable();
            table.string("platform").nullable();
            table.string("location").nullable();
            table.boolean("successful").default(true);
            table.timestamp("login_at");
            table.timestamp("logout_at").nullable();
            table.timestamps();
            table.index(["user_id", "login_at"]);
            table.index("ip_address");
            table.index("login_at");
        })
        .await
}
