use laravel::console::{Console, command};
use laravel::model::create;
use serde_json::json;

use crate::models::{ProcurementWorkflowConfig, StageDocumentConfig};
use crate::services::{audit_streams, workflow};

/// Materialize missing default workflow and stage-document configurations.
#[command("workflow:sync-defaults")]
pub async fn sync_defaults(console: &mut Console) -> laravel::Result<()> {
    let mut created_workflow_configs = 0;
    let mut created_document_configs = 0;

    for definition in workflow::defaults() {
        let mode = definition["mode"].as_str().unwrap_or_default();
        let workflow_exists = ProcurementWorkflowConfig::query()
            .filter(ProcurementWorkflowConfig::procurement_mode.eq(mode))
            .exists()
            .await?;

        if !workflow_exists {
            let config = create!(ProcurementWorkflowConfig {
                procurement_mode: mode,
                display_name: definition["name"].as_str().unwrap_or_default(),
                description: definition["description"].as_str(),
                stages: json!(workflow::default_stage_values(mode)),
                optional_stages: json!(workflow::default_optional_stage_values(mode)),
                is_active: true,
                ..
            })
            .await?;
            audit_streams::workflow_config(&config, false).await;
            created_workflow_configs += 1;
        }

        for stage in definition["stages"].as_array().into_iter().flatten() {
            let stage_id = stage["id"].as_str().unwrap_or_default();
            let document_config_exists = StageDocumentConfig::query()
                .filter(StageDocumentConfig::procurement_mode.eq(mode) & StageDocumentConfig::stage.eq(stage_id))
                .exists()
                .await?;

            if document_config_exists {
                continue;
            }

            let config = create!(StageDocumentConfig {
                stage: stage_id,
                procurement_mode: mode,
                stage_display_name: stage["name"].as_str().unwrap_or_default(),
                required_documents: json!(workflow::default_document_values(mode, stage_id, false)),
                optional_documents: json!(workflow::default_document_values(mode, stage_id, true)),
                is_active: true,
                ..
            })
            .await?;
            audit_streams::stage_document_config(&config, false).await;
            created_document_configs += 1;
        }
    }

    console.success(format!(
        "Created {created_workflow_configs} workflow config(s) and {created_document_configs} document config(s)."
    ));

    Ok(())
}
