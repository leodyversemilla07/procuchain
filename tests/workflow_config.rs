use app::models::User;
use laravel::model::update;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_from_workflow_configuration(app: Application) {
    app.get("/admin/workflow-config").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn administrators_can_view_workflow_configuration(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned())
    })
    .await?;

    app.get("/admin/workflow-config")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/workflow-configs")
        .has("workflows.0.mode");

    app.get("/admin/workflow-config/competitive_bidding/edit")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/workflow-config-edit")
        .equals("mode.value", "competitive_bidding")
        .has("allStages.0.value");

    app.get("/admin/workflow-config/competitive_bidding/preview")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/workflow-preview")
        .equals("mode.value", "competitive_bidding")
        .has("phases.pre_procurement.stages")
        .has("summary.total_stages")
        .has("allModes.0.value");

    app.put("/admin/workflow-config/competitive_bidding")
        .acting_as(&user)
        .form([
            ("stages[]", "procurement_initiation"),
            ("optional_stages[]", "procurement_initiation"),
        ])
        .await
        .assert_redirect_to("/admin/workflow-config");

    app.get("/workflow")
        .await
        .assert_inertia()
        .component("workflow")
        .equals("workflows.0.stages.0.id", "procurement_initiation")
        .equals("workflows.0.stages.0.optional", true);

    app.get("/admin/stage-documents/competitive_bidding/procurement_initiation/edit")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/stage-document-config-edit")
        .equals("mode.value", "competitive_bidding")
        .has("allDocuments.0.value");

    app.get("/admin/stage-documents?mode=competitive_bidding")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/stage-document-configs")
        .equals("selectedMode", "competitive_bidding")
        .has("preProcurement.0.stage");

    app.put("/admin/stage-documents/competitive_bidding/procurement_initiation")
        .acting_as(&user)
        .form([("required_documents[]", "purchase_request")])
        .await
        .assert_redirect();

    app.get("/workflow")
        .await
        .assert_inertia()
        .component("workflow")
        .equals("workflows.0.stages.0.required_documents.0", "purchase_request");

    app.post("/admin/stage-documents/competitive_bidding/procurement_initiation/reset")
        .acting_as(&user)
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn non_administrators_cannot_manage_workflow_configuration(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/admin/workflow-config")
        .acting_as(&user)
        .await
        .assert_forbidden();

    Ok(())
}
