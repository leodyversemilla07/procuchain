use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{FoundOrCreated, create};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::json;

use crate::models::{SettingsPolicy, StageDocumentConfig, User};
use crate::services::{audit_logs, audit_streams, workflow};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateStageDocuments {
    #[validate(distinct)]
    required_documents: Option<Vec<String>>,
    #[validate(distinct)]
    optional_documents: Option<Vec<String>>,
}

#[laravel::query]
pub struct ModeFilter {
    #[default]
    mode: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<ModeFilter>,
) -> laravel::Result<Page> {
    user.authorize(SettingsPolicy::manage_stage_document_config, ()).await?;
    let selected = if workflow::mode_definition(&filter.mode).is_some() {
        filter.mode
    } else {
        "competitive_bidding".to_owned()
    };
    let configs = StageDocumentConfig::query()
        .filter(StageDocumentConfig::procurement_mode.eq(&selected))
        .get()
        .await?;
    let mode_def = workflow::mode_definition(&selected).expect("selected workflow mode exists");
    let mut phases = [Vec::new(), Vec::new(), Vec::new()];
    for stage in mode_def["stages"].as_array().into_iter().flatten() {
        let id = stage["id"].as_str().unwrap_or_default();
        let config = configs.iter().find(|config| config.stage == id);
        let required = config
            .map(|row| workflow::string_values(&row.required_documents))
            .unwrap_or_else(|| workflow::default_document_values(&selected, id, false));
        let optional = config
            .and_then(|row| row.optional_documents.as_ref())
            .map(workflow::string_values)
            .unwrap_or_else(|| workflow::default_document_values(&selected, id, true));
        let index = match stage["phase"].as_str().unwrap_or_default() {
            "pre_procurement" => 0,
            "procurement" => 1,
            _ => 2,
        };
        phases[index].push(json!({
            "stage": id, "display_name": stage["name"], "description": stage["description"],
            "phase": stage["phase"], "phase_display_name": stage["phase_display_name"],
            "required_count": required.len(), "optional_count": optional.len(),
            "total_count": required.len() + optional.len(), "is_customized": config.is_some(),
            "updated_at": null, "updated_by": null,
        }));
    }
    let modes: Vec<_> = workflow::defaults()
        .iter()
        .map(|mode| {
            json!({
                "value": mode["mode"], "display_name": mode["name"], "is_alternative": mode["is_alternative_mode"]
            })
        })
        .collect();
    let selected_name = mode_def["name"].clone();
    let pre_procurement = phases[0].clone();
    let procurement = phases[1].clone();
    let post_procurement = phases[2].clone();
    Ok(inertia::render(
        "admin/stage-document-configs",
        props! {
            selectedMode => selected,
            selectedModeDisplayName => selected_name,
            modes,
            preProcurement => pre_procurement,
            procurement,
            postProcurement => post_procurement,
        },
    ))
}

pub async fn edit(
    Authenticated(user): Authenticated<User>,
    Params((mode, stage_id)): Params<(String, String)>,
) -> laravel::Result<Page> {
    user.authorize(SettingsPolicy::manage_stage_document_config, ()).await?;
    let Some(stage) = workflow::stage_definition(&mode, &stage_id) else {
        return Err(laravel::abort(404));
    };
    let Some(mode_def) = workflow::mode_definition(&mode) else {
        return Err(laravel::abort(404));
    };
    let config = StageDocumentConfig::query()
        .filter(StageDocumentConfig::procurement_mode.eq(&mode) & StageDocumentConfig::stage.eq(&stage_id))
        .first()
        .await?;
    let required = config
        .as_ref()
        .map(|row| workflow::string_values(&row.required_documents))
        .unwrap_or_else(|| workflow::default_document_values(&mode, &stage_id, false));
    let optional = config
        .as_ref()
        .and_then(|row| row.optional_documents.as_ref())
        .map(workflow::string_values)
        .unwrap_or_else(|| workflow::default_document_values(&mode, &stage_id, true));
    let mode_data = json!({"value": mode, "display_name": mode_def["name"]});
    let stage_data = json!({
        "value": stage_id, "display_name": stage["name"], "description": stage["description"],
        "phase": stage["phase"], "phase_display_name": stage["phase_display_name"]
    });
    let documents = workflow::document_types().to_vec();
    Ok(inertia::render(
        "admin/stage-document-config-edit",
        props! {
            mode => mode_data, stage => stage_data,
            currentRequiredDocuments => required,
            currentOptionalDocuments => optional,
            allDocuments => documents,
        },
    ))
}

pub async fn update_config(
    Authenticated(user): Authenticated<User>,
    Params((mode, stage_id)): Params<(String, String)>,
    Valid(input): Valid<UpdateStageDocuments>,
) -> laravel::Result<Redirect> {
    user.authorize(SettingsPolicy::manage_stage_document_config, ()).await?;
    let Some(stage) = workflow::stage_definition(&mode, &stage_id) else {
        return Err(laravel::abort(404));
    };
    let required = input.required_documents.unwrap_or_default();
    let optional = input.optional_documents.unwrap_or_default();
    if required
        .iter()
        .chain(&optional)
        .any(|document| !workflow::document_is_known(document))
        || required.iter().any(|document| optional.contains(document))
    {
        laravel::validation::invalid!(required_documents => "Choose document types from the available list without duplicates across both groups.");
    }
    let required_count = required.len();
    let optional_count = optional.len();
    let config = StageDocumentConfig::update_or_create(
        StageDocumentConfig::procurement_mode.eq(&mode) & StageDocumentConfig::stage.eq(&stage_id),
        create!(StageDocumentConfig {
            stage_display_name: stage["name"].as_str().unwrap_or_default(),
            required_documents: json!(required),
            optional_documents: json!(optional),
            updated_by: Some(user.id),
            is_active: true,
            ..
        }),
    )
    .found_or_created()
    .await?;
    let updated = matches!(config, FoundOrCreated::Found(_));
    let config = config.into_model();
    audit_streams::stage_document_config(&config, updated).await;
    let subject_id = format!("{mode}:{stage_id}");
    audit_logs::record(
        "admin.stage_document_config_updated",
        Some("stage_document_config"),
        Some(&subject_id),
        None,
        Some(json!({"required_count": required_count, "optional_count": optional_count})),
    )
    .await;
    Ok(redirect!(index).with("mode", mode))
}

pub async fn reset(
    Authenticated(user): Authenticated<User>,
    Params((mode, stage_id)): Params<(String, String)>,
) -> laravel::Result<Redirect> {
    user.authorize(SettingsPolicy::manage_stage_document_config, ()).await?;
    if workflow::stage_definition(&mode, &stage_id).is_none() {
        return Err(laravel::abort(404));
    }
    StageDocumentConfig::query()
        .filter(StageDocumentConfig::procurement_mode.eq(&mode) & StageDocumentConfig::stage.eq(&stage_id))
        .delete()
        .await?;
    let subject_id = format!("{mode}:{stage_id}");
    audit_logs::record(
        "admin.stage_document_config_reset",
        Some("stage_document_config"),
        Some(&subject_id),
        None,
        None,
    )
    .await;
    Ok(redirect!(index).with("mode", mode))
}
