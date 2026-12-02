use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_invitations", |table| {
            table.id();
            table.string("email").unique();
            table.string("name");
            table.string("role");
            table.string("token").unique();
            table.foreign_id("invited_by").references("users").cascade_on_delete();
            table.timestamp("expires_at");
            table.timestamp("accepted_at").nullable();
            table.foreign_id("user_id").nullable().constrained().null_on_delete();
            table.boolean("revoked").default(false);
            table.timestamp("revoked_at").nullable();
            table.foreign_id("revoked_by").nullable().references("users").null_on_delete();
            table.timestamps();
            table.index(["expires_at", "accepted_at", "revoked"]);
        })
        .await
}
