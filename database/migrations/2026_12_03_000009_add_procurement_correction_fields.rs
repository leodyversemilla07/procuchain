use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("procurements", |table| {
            table.string("bac_resolution_number").nullable();
            table.date("bac_resolution_date").nullable();
            table.string("philgeps_reference").nullable();
            table.date("philgeps_posting_date").nullable();
            table.string("approved_by").nullable();
            table.date("approval_date").nullable();
        })
        .await?;

    tx.schema()
        .create("procurement_metadata_corrections", |table| {
            table.id();
            table.foreign_id("procurement_id").constrained().cascade_on_delete();
            table.string("correction_type").length(100);
            table.text("reason");
            table.string("corrected_by").length(255);
            table.string("user_address").length(128).nullable();
            table.json("original_values");
            table.json("corrected_values");
            table.json("changed_fields");
            table.string("txid").length(128).nullable();
            table.boolean("is_blockchain_verified").default(false);
            table.boolean("has_breach").default(false);
            table.timestamp("corrected_at");
            table.timestamps();
            table.index(["procurement_id", "correction_type"]);
            table.index("txid");
            table.index("corrected_at");
        })
        .await
}
