use laravel::auth::Authenticated;
use laravel::http::{StatusCode, UploadedFile};
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Valid};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::jobs::publish_procurement_document::PublishProcurementDocument;
use crate::models::{
    Procurement, ProcurementDocument, ProcurementDocumentPolicy, ProcurementPolicy, ProcurementStage, User,
};
use crate::services::{audit_logs, blockchain_jobs, workflow};

#[laravel::input]
#[validate(authenticated)]
pub struct UploadProcurementDocument {
    #[validate(required, max_length(100))]
    document_type: String,
    #[validate(max_length(500))]
    description: Option<String>,
    #[validate(required, mimes("pdf"), max_kilobytes(51200))]
    document_file: UploadedFile,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ValidateStageUpload {
    #[validate(required, max_length(100))]
    document_type: String,
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
) -> laravel::Result<Page> {
    show_stage(&user, &pr_number, &stage).await
}

pub async fn show_initiation(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Page> {
    show_stage(&user, &pr_number, "procurement_initiation").await
}

async fn show_stage(user: &User, pr_number: &str, stage: &str) -> laravel::Result<Page> {
    let procurement = find_procurement(pr_number).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow_stage(&workflow, stage).ok_or_else(|| laravel::abort(403))?;
    let guide = document_guide(stage_config, stage, &workflow);
    let documents = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .filter(ProcurementDocument::stage.eq(stage))
        .filter(ProcurementDocument::is_active.eq(true))
        .order_by(ProcurementDocument::uploaded_at.desc())
        .get()
        .await?;
    let uploaded_documents: Vec<_> = documents
        .iter()
        .map(|document| {
            json!({
                "id": document.id,
                "document_type": document.document_type,
                "filename": document.filename,
                "description": document.description,
                "uploaded_at": document.uploaded_at,
                "blockchain_write_status": document.blockchain_write_status,
                "blockchain_write_error": document.blockchain_write_error,
                "txid": document.txid,
            })
        })
        .collect();

    Ok(inertia::render(
        "bac-secretariat/stage-upload",
        props! {
            procurement => json!({
                "pr_number": procurement.pr_number,
                "title": procurement.title,
                "status": procurement.current_status,
                "stage_value": stage,
                "current_stage": procurement.current_stage,
                "blockchain_write_status": procurement.blockchain_write_status,
                "delivery_location": procurement.delivery_location,
                "delivery_date": procurement.delivery_date.map(|date| date.to_string()),
                "delivery_term_days": procurement.delivery_term_days,
            }),
            documentGuide => guide,
            uploadedDocuments => uploaded_documents,
            workflowInfo => workflow_progress(&procurement, &workflow).await?,
        },
    ))
}

/// The workflow mode and stage progress shown on the stage upload page.
async fn workflow_progress(procurement: &Procurement, workflow_config: &Value) -> laravel::Result<Value> {
    let stages = ProcurementStage::query()
        .filter(ProcurementStage::procurement_id.eq(procurement.id))
        .get()
        .await?;
    let completed: Vec<&str> = stages
        .iter()
        .filter(|stage| stage.completed_at.is_some() || stage.status == "completed")
        .map(|stage| stage.stage.as_str())
        .collect();
    let current_stage = procurement.current_stage.as_deref();

    let workflow_stages: Vec<Value> = workflow_config["stages"]
        .as_array()
        .map(|stages| {
            stages
                .iter()
                .map(|stage| {
                    let value = stage["id"].as_str().unwrap_or_default();
                    let phase = workflow::phase_for_stage(value);
                    json!({
                        "value": value,
                        "display_name": stage["name"],
                        "is_optional": stage["optional"] == true,
                        "is_current": current_stage == Some(value),
                        "is_completed": completed.contains(&value),
                        "url": stage_url(&procurement.pr_number, value, &phase),
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let current_index = workflow_stages
        .iter()
        .position(|stage| stage["is_current"] == true)
        .map(|index| index as i64)
        .unwrap_or_default();
    let total_stages = workflow_stages.len() as i64;
    let completed_count = workflow_stages
        .iter()
        .filter(|stage| stage["is_completed"] == true)
        .count() as i64;
    let progress_percentage = if total_stages == 0 {
        0
    } else {
        ((completed_count as f64 / total_stages as f64) * 100.0).round() as i64
    };

    Ok(json!({
        "mode": {
            "value": workflow_config["mode"],
            "display_name": workflow_config["name"],
            "description": workflow_config["description"],
            "irr_section": workflow_config["irr_section"],
        },
        "workflow": {
            "stages": workflow_stages,
            "current_index": current_index,
            "total_stages": total_stages,
            "progress_percentage": progress_percentage,
        },
    }))
}

/// The URL of a stage page for the procurement.
fn stage_url(pr_number: &str, stage: &str, phase: &workflow::ProcurementPhase) -> String {
    if stage == "procurement_initiation" {
        return format!("/bac-secretariat/procurement/{pr_number}/{stage}");
    }

    format!("/bac-secretariat/{}/{pr_number}/{stage}", phase.slug)
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
    Valid(input): Valid<UploadProcurementDocument>,
) -> laravel::Result<Response> {
    store_stage(&user, &pr_number, &stage, input).await
}

pub async fn store_initiation(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
    Valid(input): Valid<UploadProcurementDocument>,
) -> laravel::Result<Response> {
    store_stage(&user, &pr_number, "procurement_initiation", input).await
}

async fn store_stage(
    user: &User,
    pr_number: &str,
    stage: &str,
    input: UploadProcurementDocument,
) -> laravel::Result<Response> {
    let mut procurement = find_procurement(pr_number).await?;
    user.authorize(ProcurementDocumentPolicy::upload, &procurement).await?;
    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow_stage(&workflow, stage).ok_or_else(|| laravel::abort(403))?;
    let mut errors = InvalidInput::new();
    let allowed_documents = workflow::string_values(&stage_config["required_documents"])
        .into_iter()
        .chain(workflow::string_values(&stage_config["optional_documents"]))
        .collect::<Vec<_>>();
    if !allowed_documents
        .iter()
        .any(|document| document == &input.document_type)
    {
        errors.add("document_type", "Choose a document type configured for this stage.");
    }
    if !workflow::document_is_known(&input.document_type) {
        errors.add("document_type", "Choose a valid document type.");
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let bytes = input.document_file.bytes().await?;
    if bytes.is_empty() {
        return Err(InvalidInput::new()
            .with("document_file", "The uploaded PDF is empty.")
            .into());
    }
    let mut digest = Sha256::new();
    digest.update(&bytes);
    let hash = format!("{:x}", digest.finalize());
    let filename: String = input.document_file.client_name().chars().take(255).collect();
    let mime_type = input.document_file.content_type().map(str::to_owned);
    let file_size = bytes.len() as i64;
    let uploaded_at = laravel::now();
    let storage_path = input.document_file.store("temp/blockchain-uploads").await?;
    let file_key = format!(
        "{}/{}/{}/{}_{}_{}.pdf",
        procurement.pr_number,
        workflow::phase_for_stage(stage).slug,
        stage,
        input.document_type,
        uploaded_at.format("%Y%m%d%H%M%S%f"),
        &hash[..7]
    );
    let mut document = create!(ProcurementDocument {
        procurement_id: procurement.id,
        document_type: &input.document_type,
        stage,
        filename: &filename,
        file_key: &file_key,
        storage_path: &storage_path,
        mime_type,
        file_size,
        hash: &hash,
        description: input.description,
        uploaded_by: &user.name,
        user_address: user.blockchain_address.as_deref(),
        blockchain_write_status: "pending",
        is_blockchain_verified: false,
        has_breach: false,
        is_active: true,
        uploaded_at,
        ..
    })
    .await?;
    let job_id = PublishProcurementDocument {
        procurement: procurement.clone(),
        document: document.clone(),
        user_id: Some(user.id),
    }
    .dispatch()
    .await?
    .expect("non-unique jobs are always queued")
    .to_string();
    update!(document {
        job_id: Some(job_id.clone())
    })
    .await?;
    update!(procurement {
        job_id: Some(job_id.clone()),
        blockchain_write_status: "pending".to_owned(),
        blockchain_write_error: None::<String>,
    })
    .await?;
    if let Err(error) = blockchain_jobs::start(&job_id, procurement.id).await {
        tracing::warn!(%error, %job_id, "Failed to initialize blockchain job status");
    }
    audit_logs::record(
        "procurement.document_uploaded",
        Some("document"),
        Some(&document.id.to_string()),
        None,
        Some(json!({
            "pr_number": procurement.pr_number,
            "stage": stage,
            "document_type": document.document_type,
            "hash": document.hash,
            "job_id": job_id,
        })),
    )
    .await;

    Ok((
        StatusCode::ACCEPTED,
        Json(json!({
            "job_id": job_id,
            "status": "pending",
            "document_type": input.document_type,
        })),
    )
        .into_response())
}

pub async fn document_guide_json(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
) -> laravel::Result<Json<Value>> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow_stage(&workflow, &stage).ok_or_else(|| laravel::abort(403))?;
    Ok(Json(document_guide(stage_config, &stage, &workflow)))
}

pub async fn initiation_document_guide(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Json<Value>> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow_stage(&workflow, "procurement_initiation").ok_or_else(|| laravel::abort(403))?;
    Ok(Json(document_guide(stage_config, "procurement_initiation", &workflow)))
}

pub async fn check_completion(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
) -> laravel::Result<Json<Value>> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow_stage(&workflow, &stage).ok_or_else(|| laravel::abort(403))?;
    let uploaded = uploaded_document_types(procurement.id, &stage).await?;
    let required = workflow::string_values(&stage_config["required_documents"]);
    let missing: Vec<_> = required
        .iter()
        .filter(|document_type| !uploaded.contains(document_type))
        .cloned()
        .collect();
    let completed_count = required.len() - missing.len();
    let completion_percentage = if required.is_empty() {
        100.0
    } else {
        (completed_count as f64 / required.len() as f64 * 100.0 * 100.0).round() / 100.0
    };

    Ok(Json(json!({
        "can_complete": missing.is_empty(),
        "required_documents": required,
        "uploaded_documents": uploaded,
        "missing_documents": missing,
        "completion_percentage": completion_percentage,
        "mode": procurement.procurement_mode,
        "mode_display_name": workflow["name"],
        "is_alternative_mode": workflow["is_alternative_mode"] == true,
    })))
}

pub async fn validate_upload(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
    Valid(input): Valid<ValidateStageUpload>,
) -> laravel::Result<Response> {
    validate_stage_upload(&user, &pr_number, &stage, input).await
}

pub async fn validate_initiation_upload(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
    Valid(input): Valid<ValidateStageUpload>,
) -> laravel::Result<Response> {
    validate_stage_upload(&user, &pr_number, "procurement_initiation", input).await
}

async fn validate_stage_upload(
    user: &User,
    pr_number: &str,
    stage: &str,
    input: ValidateStageUpload,
) -> laravel::Result<Response> {
    let procurement = find_procurement(pr_number).await?;
    user.authorize(ProcurementDocumentPolicy::upload, &procurement).await?;
    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow_stage(&workflow, stage).ok_or_else(|| laravel::abort(403))?;
    let uploaded = uploaded_document_types(procurement.id, stage).await?;
    let document = workflow::document_types()
        .iter()
        .find(|document| document["value"] == input.document_type);

    let Some(document) = document else {
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({ "valid": false, "errors": ["Invalid document type"], "warnings": [] })),
        )
            .into_response());
    };

    let display_name = document["display_name"].as_str().unwrap_or(&input.document_type);
    let allowed = workflow::string_values(&stage_config["required_documents"])
        .into_iter()
        .chain(workflow::string_values(&stage_config["optional_documents"]))
        .any(|value| value == input.document_type);
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    if !allowed {
        let usual_stage = workflow["stages"].as_array().into_iter().flatten().find(|candidate| {
            candidate["id"] != stage
                && workflow::string_values(&candidate["required_documents"])
                    .into_iter()
                    .chain(workflow::string_values(&candidate["optional_documents"]))
                    .any(|value| value == input.document_type)
        });
        if let Some(usual_stage) = usual_stage {
            let name = usual_stage["name"].as_str().unwrap_or("another");
            warnings.push(format!(
                "Document type \"{display_name}\" is typically required for {name} stage, not {}. Please verify this is correct.",
                stage_config["name"].as_str().unwrap_or(stage)
            ));
        } else {
            errors.push(format!(
                "Document type \"{display_name}\" is not valid for stage \"{}\" in {} procurement mode.",
                stage_config["name"].as_str().unwrap_or(stage),
                workflow["name"].as_str().unwrap_or(&procurement.procurement_mode)
            ));
        }
    }

    if uploaded.contains(&input.document_type) {
        warnings.push(format!(
            "A document of type \"{display_name}\" has already been uploaded for this stage. Uploading another will create a duplicate."
        ));
    }
    if workflow["is_alternative_mode"] == true && errors.is_empty() {
        warnings.push(format!(
            "Note: {} uses simplified documentation requirements per NGPA IRR {}.",
            workflow["name"].as_str().unwrap_or(&procurement.procurement_mode),
            workflow["irr_section"].as_str().unwrap_or("")
        ));
    }

    Ok(Json(json!({
        "valid": errors.is_empty(),
        "errors": errors,
        "warnings": warnings,
    }))
    .into_response())
}

async fn find_procurement(pr_number: &str) -> laravel::Result<Procurement> {
    Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
}

async fn uploaded_document_types(procurement_id: i64, stage: &str) -> laravel::Result<Vec<String>> {
    let documents = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement_id))
        .filter(ProcurementDocument::stage.eq(stage))
        .get()
        .await?;
    let mut types = Vec::new();
    for document in documents {
        if workflow::document_is_known(&document.document_type) && !types.contains(&document.document_type) {
            types.push(document.document_type);
        }
    }
    Ok(types)
}

async fn active_workflow(mode: &str) -> laravel::Result<Value> {
    workflow::active_workflows()
        .await?
        .into_iter()
        .find(|item| item["mode"] == mode)
        .ok_or_else(|| laravel::abort(403))
}

fn workflow_stage<'a>(workflow: &'a Value, stage: &str) -> Option<&'a Value> {
    workflow["stages"].as_array()?.iter().find(|item| item["id"] == stage)
}

fn document_guide(stage: &Value, stage_id: &str, workflow_config: &Value) -> Value {
    let documents = workflow::document_types();
    let map_documents = |key: &str| -> Vec<Value> {
        workflow::string_values(&stage[key])
            .into_iter()
            .map(|value| {
                documents
                    .iter()
                    .find(|document| document["value"] == value)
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
    };
    let required_documents = map_documents("required_documents");
    let optional_documents = map_documents("optional_documents");
    let phase = workflow::phase_for_stage(stage_id);
    json!({
        "stage": stage_id,
        "is_optional": stage["optional"] == true,
        "is_repeatable": stage["repeatable"] == true,
        "stage_display_name": stage["name"],
        "phase": phase.slug,
        "phase_key": phase.key,
        "description": stage["description"],
        "mode": workflow_config["mode"],
        "mode_display_name": workflow_config["name"],
        "ngpa_reference": workflow_config["irr_section"],
        "is_alternative_mode": workflow_config["is_alternative_mode"],
        "counts": {
            "required_count": required_documents.len(),
            "optional_count": optional_documents.len(),
            "total_count": required_documents.len() + optional_documents.len(),
        },
        "required_documents": required_documents,
        "optional_documents": optional_documents,
    })
}
