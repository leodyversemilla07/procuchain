use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("procurement_workflow_configs", |table| {
            table.id();
            table.string("procurement_mode").unique();
            table.string("display_name");
            table.text("description").nullable();
            table.jsonb("stages");
            table.jsonb("optional_stages").nullable();
            table.boolean("is_active").default(true);
            table.foreign_id("updated_by").nullable().references("users").null_on_delete();
            table.timestamps();
            table.index("is_active");
        })
        .await
}
