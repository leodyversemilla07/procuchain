use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{FoundOrCreated, create};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::{Value, json};

use crate::models::{ProcurementWorkflowConfig, SettingsPolicy, User};
use crate::services::{audit_logs, audit_streams, workflow};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateWorkflow {
    #[validate(required, min_items(1), distinct)]
    stages: Vec<String>,
    #[validate(distinct)]
    optional_stages: Option<Vec<String>>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(SettingsPolicy::manage_workflow_config, ()).await?;
    let configs = ProcurementWorkflowConfig::query().get().await?;
    let workflows: Vec<_> = workflow::defaults()
        .iter()
        .map(|default| {
            let mode = default["mode"].as_str().unwrap_or_default();
            let config = configs.iter().find(|config| config.procurement_mode == mode);
            let stages = config.map(|config| workflow::string_values(&config.stages)).unwrap_or_else(|| workflow::stage_values(mode));
            json!({
                "mode": mode,
                "display_name": default["name"],
                "description": default["description"],
                "irr_section": default["irr_section"],
                "is_alternative_mode": default["is_alternative_mode"],
                "stage_count": stages.len(),
                "optional_stage_count": config.map(|config| config.optional_stages.as_ref().map(workflow::string_values).unwrap_or_default().len()).unwrap_or_else(|| workflow::default_optional_stage_values(mode).len()),
                "required_stage_count": stages.len(),
                "is_customized": config.is_some(),
                "updated_at": null,
                "updated_by": null,
            })
        })
        .collect();
    Ok(inertia::render("admin/workflow-configs", props! { workflows }))
}

pub async fn preview(Authenticated(user): Authenticated<User>, Params(mode): Params<String>) -> laravel::Result<Page> {
    user.authorize(SettingsPolicy::manage_workflow_config, ()).await?;
    let Some(definition) = workflow::mode_definition(&mode) else {
        return Err(laravel::abort(404));
    };

    let workflows = workflow::active_workflows().await?;
    let stages = workflows
        .iter()
        .find(|workflow| workflow["mode"] == mode)
        .and_then(|workflow| workflow["stages"].as_array())
        .cloned()
        .unwrap_or_default();

    let mut pre_procurement = Vec::new();
    let mut procurement = Vec::new();
    let mut post_procurement = Vec::new();
    let mut optional_stages = 0;
    let mut total_required_documents = 0;
    let mut total_optional_documents = 0;

    for stage in &stages {
        let stage_id = stage["id"].as_str().unwrap_or_default();
        let required_documents = document_entries(&workflow::string_values(&stage["required_documents"]));
        let optional_documents = document_entries(&workflow::string_values(&stage["optional_documents"]));
        let is_optional = stage["optional"] == true;

        optional_stages += usize::from(is_optional);
        total_required_documents += required_documents.len();
        total_optional_documents += optional_documents.len();

        let phase = workflow::phase_for_stage(stage_id);
        let entry = json!({
            "stage": stage_id,
            "display_name": stage["name"],
            "description": stage["description"],
            "phase": phase.key,
            "phase_display_name": phase.display_name,
            "is_optional": is_optional,
            "required_documents": required_documents,
            "optional_documents": optional_documents,
            "document_counts": {
                "required_count": required_documents.len(),
                "optional_count": optional_documents.len(),
                "total_count": required_documents.len() + optional_documents.len(),
            },
        });

        match phase.key {
            "pre_procurement" => pre_procurement.push(entry),
            "post_procurement" => post_procurement.push(entry),
            _ => procurement.push(entry),
        }
    }

    let phases = json!({
        "pre_procurement": { "name": "Pre-Procurement Phase", "stages": pre_procurement },
        "procurement": { "name": "Procurement Phase", "stages": procurement },
        "post_procurement": { "name": "Post-Procurement Phase", "stages": post_procurement },
    });

    let summary = json!({
        "total_stages": stages.len(),
        "optional_stages": optional_stages,
        "required_stages": stages.len() - optional_stages,
        "total_required_documents": total_required_documents,
        "total_optional_documents": total_optional_documents,
    });

    let all_modes: Vec<Value> = workflow::defaults()
        .iter()
        .map(|mode| {
            json!({
                "value": mode["mode"],
                "display_name": mode["name"],
                "description": mode["description"],
                "irr_section": mode["irr_section"],
                "is_alternative_mode": mode["is_alternative_mode"],
            })
        })
        .collect();

    let mode_data = json!({
        "value": definition["mode"],
        "display_name": definition["name"],
        "description": definition["description"],
        "irr_section": definition["irr_section"],
        "is_alternative_mode": definition["is_alternative_mode"],
    });

    Ok(inertia::render(
        "admin/workflow-preview",
        props! {
            mode => mode_data,
            phases => phases,
            summary => summary,
            allModes => all_modes,
        },
    ))
}

fn document_entries(values: &[String]) -> Vec<Value> {
    let documents = workflow::document_types();
    values
        .iter()
        .map(|value| {
            documents
                .iter()
                .find(|document| document["value"] == *value)
                .map(|document| {
                    json!({
                        "value": value,
                        "display_name": document["display_name"],
                        "description": document["description"],
                    })
                })
                .unwrap_or_else(
                    || json!({ "value": value, "display_name": value.replace('_', " "), "description": "" }),
                )
        })
        .collect()
}

pub async fn edit(Authenticated(user): Authenticated<User>, Params(mode): Params<String>) -> laravel::Result<Page> {
    user.authorize(SettingsPolicy::manage_workflow_config, ()).await?;
    let Some(definition) = workflow::mode_definition(&mode) else {
        return Err(laravel::abort(404));
    };
    let config = ProcurementWorkflowConfig::query()
        .filter(ProcurementWorkflowConfig::procurement_mode.eq(&mode))
        .first()
        .await?;
    let current_stages = config
        .as_ref()
        .map(|row| workflow::string_values(&row.stages))
        .unwrap_or_else(|| workflow::stage_values(&mode));
    let current_optional = config
        .as_ref()
        .and_then(|row| row.optional_stages.as_ref())
        .map(workflow::string_values)
        .unwrap_or_else(|| workflow::default_optional_stage_values(&mode));
    let mode_data = json!({"value": mode, "display_name": definition["name"], "description": definition["description"], "irr_section": definition["irr_section"]});
    let all_stages: Vec<_> = definition["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|stage| {
            json!({
                "value": stage["id"], "display_name": stage["name"], "description": stage["description"],
                "phase": stage["phase"], "phase_display_name": stage["phase_display_name"]
            })
        })
        .collect();
    let default_stages = workflow::default_stage_values(&mode);
    let default_optional_stages = workflow::default_optional_stage_values(&mode);
    Ok(inertia::render(
        "admin/workflow-config-edit",
        props! {
            mode => mode_data,
            currentStages => current_stages,
            currentOptionalStages => current_optional,
            defaultStages => default_stages,
            defaultOptionalStages => default_optional_stages,
            allStages => all_stages,
        },
    ))
}

pub async fn update_config(
    Authenticated(user): Authenticated<User>,
    Params(mode): Params<String>,
    Valid(input): Valid<UpdateWorkflow>,
) -> laravel::Result<Redirect> {
    user.authorize(SettingsPolicy::manage_workflow_config, ()).await?;
    let allowed = workflow::stage_values(&mode);
    if allowed.is_empty() || input.stages.iter().any(|stage| !allowed.contains(stage)) {
        laravel::validation::invalid!(stages => "Choose stages from this procurement workflow.");
    }
    let optional = input.optional_stages.unwrap_or_default();
    if optional.iter().any(|stage| !input.stages.contains(stage)) {
        laravel::validation::invalid!(optional_stages => "Optional stages must also be selected.");
    }
    let stage_count = input.stages.len();
    let optional_stage_count = optional.len();
    let definition = workflow::mode_definition(&mode).expect("validated workflow mode");
    let config = ProcurementWorkflowConfig::update_or_create(
        ProcurementWorkflowConfig::procurement_mode.eq(&mode),
        create!(ProcurementWorkflowConfig {
            display_name: definition["name"].as_str().unwrap_or_default(),
            description: definition["description"].as_str(),
            stages: json!(input.stages),
            optional_stages: json!(optional),
            updated_by: Some(user.id),
            is_active: true,
            ..
        }),
    )
    .found_or_created()
    .await?;
    let updated = matches!(config, FoundOrCreated::Found(_));
    let config = config.into_model();
    audit_streams::workflow_config(&config, updated).await;
    audit_logs::record(
        "admin.workflow_config_updated",
        Some("workflow_config"),
        Some(&mode),
        None,
        Some(json!({"stages_count": stage_count, "optional_stages_count": optional_stage_count})),
    )
    .await;
    Ok(redirect!(index))
}

pub async fn reset(
    Authenticated(user): Authenticated<User>,
    Params(mode): Params<String>,
) -> laravel::Result<Redirect> {
    user.authorize(SettingsPolicy::manage_workflow_config, ()).await?;
    if workflow::mode_definition(&mode).is_none() {
        return Err(laravel::abort(404));
    }
    ProcurementWorkflowConfig::query()
        .filter(ProcurementWorkflowConfig::procurement_mode.eq(&mode))
        .delete()
        .await?;
    audit_logs::record(
        "admin.workflow_config_reset",
        Some("workflow_config"),
        Some(&mode),
        None,
        None,
    )
    .await;
    Ok(redirect!(index))
}
