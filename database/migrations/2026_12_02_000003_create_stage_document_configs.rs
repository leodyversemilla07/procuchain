use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stage_document_configs", |table| {
            table.id();
            table.string("stage");
            table.string("procurement_mode");
            table.string("stage_display_name");
            table.jsonb("required_documents");
            table.jsonb("optional_documents").nullable();
            table.boolean("is_active").default(true);
            table.foreign_id("updated_by").nullable().references("users").null_on_delete();
            table.timestamps();
            table.unique(["stage", "procurement_mode"]);
            table.index(["stage", "is_active"]);
            table.index(["procurement_mode", "is_active"]);
        })
        .await
}
