use app::models::{ProcurementWorkflowConfig, StageDocumentConfig};
use app::services::workflow;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn sync_defaults_creates_missing_rows_without_overwriting_custom_configuration(
    app: Application,
) -> laravel::Result<()> {
    create!(ProcurementWorkflowConfig {
        procurement_mode: "competitive_bidding",
        display_name: "Custom workflow",
        description: Some("Keep this description."),
        stages: json!(["procurement_initiation"]),
        optional_stages: json!([]),
        is_active: true,
        ..
    })
    .await?;

    create!(StageDocumentConfig {
        stage: "procurement_initiation",
        procurement_mode: "competitive_bidding",
        stage_display_name: "Custom initiation",
        required_documents: json!(["purchase_request"]),
        optional_documents: json!([]),
        is_active: true,
        ..
    })
    .await?;

    let expected_workflow_count = workflow::defaults().len();
    let expected_document_count: usize = workflow::defaults()
        .iter()
        .map(|definition| definition["stages"].as_array().map_or(0, Vec::len))
        .sum();

    app.command("workflow:sync-defaults").await.assert_successful();

    assert_eq!(
        ProcurementWorkflowConfig::query().count().await?,
        expected_workflow_count as u64
    );
    assert_eq!(
        StageDocumentConfig::query().count().await?,
        expected_document_count as u64
    );

    let custom_workflow = ProcurementWorkflowConfig::query()
        .filter(ProcurementWorkflowConfig::procurement_mode.eq("competitive_bidding"))
        .first()
        .await?
        .expect("custom workflow config should remain");
    assert_eq!(custom_workflow.display_name, "Custom workflow");
    assert_eq!(custom_workflow.description.as_deref(), Some("Keep this description."));
    assert_eq!(custom_workflow.stages, json!(["procurement_initiation"]));

    let custom_stage = StageDocumentConfig::query()
        .filter(
            StageDocumentConfig::procurement_mode.eq("competitive_bidding")
                & StageDocumentConfig::stage.eq("procurement_initiation"),
        )
        .first()
        .await?
        .expect("custom stage config should remain");
    assert_eq!(custom_stage.stage_display_name, "Custom initiation");
    assert_eq!(custom_stage.required_documents, json!(["purchase_request"]));

    app.command("workflow:sync-defaults").await.assert_successful();

    assert_eq!(
        ProcurementWorkflowConfig::query().count().await?,
        expected_workflow_count as u64
    );
    assert_eq!(
        StageDocumentConfig::query().count().await?,
        expected_document_count as u64
    );

    Ok(())
}
