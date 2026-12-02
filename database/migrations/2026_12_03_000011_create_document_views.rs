use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("document_views", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("file_key");
            table.string("pr_number");
            table.string("procurement_title").nullable();
            table.string("document_type").nullable();
            table.string("stage").nullable();
            table.string("ip_address");
            table.string("user_agent").nullable();
            table.integer("view_duration").nullable();
            table.json("metadata").nullable();
            table.timestamp("viewed_at");
            table.timestamps();
            table.index(["user_id", "file_key"]);
            table.index(["pr_number", "viewed_at"]);
            table.index(["file_key", "viewed_at"]);
            table.index("viewed_at");
        })
        .await
}
