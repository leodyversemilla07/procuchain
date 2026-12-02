use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("procurements", |table| {
            table.id();
            table.string("pr_number").unique();
            table.string("app_reference").nullable();
            table.string("title");
            table.text("description").nullable();
            table.string("other_description").nullable();
            table.string("category");
            table.string("procurement_mode");
            table.string("negotiated_procurement_type").nullable();
            table.string("office").nullable();
            table.string("end_user").nullable();
            table.string("fund_source").nullable();
            table.string("prepared_by").nullable();
            table.decimal("abc_amount", 15, 2).default(0);
            table.string("user_id").nullable();
            table.string("user_address").nullable();
            table.string("current_stage").nullable();
            table.string("current_status").nullable();
            table.string("previous_status").nullable();
            table.integer("stage_progress").default(0);
            table.integer("documents_count").default(0);
            table.timestamp("initiated_at").nullable();
            table.string("txid").nullable();
            table.string("metadata_txid").nullable();
            table.string("status_txid").nullable();
            table.string("job_id").nullable().unique();
            table.string("blockchain_write_status").default("pending");
            table.text("blockchain_write_error").nullable();
            table.boolean("is_blockchain_verified").default(false);
            table.boolean("has_breach").default(false);
            table.boolean("is_active").default(true);
            table.timestamps();
            table.index("current_stage");
            table.index("current_status");
            table.index("procurement_mode");
            table.index("category");
            table.index("user_id");
            table.index("blockchain_write_status");
        })
        .await
}
