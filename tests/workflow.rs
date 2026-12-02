use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_view_the_workflow_with_php_default_definitions(app: Application) {
    app.get("/workflow")
        .await
        .assert_ok()
        .assert_inertia()
        .component("workflow")
        .has("workflows.0.stages.0")
        .equals("workflows.0.mode", "competitive_bidding")
        .equals("workflows.0.stages.0.id", "procurement_initiation")
        .equals(
            "workflows.0.stages.0.documents.0",
            "Procurement Initiation Document (PDF)",
        )
        .equals("workflows.10.mode", "direct_procurement_for_sti");
}
