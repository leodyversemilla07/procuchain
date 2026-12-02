use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Valid};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::jobs::publish_procurement_document::PublishProcurementDocument;
use crate::models::{Procurement, ProcurementDocument, ProcurementDocumentPolicy, ProcurementPolicy, User};
use crate::services::workflow;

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

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
) -> laravel::Result<Page> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;
    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow_stage(&workflow, &stage).ok_or_else(|| laravel::abort(403))?;
    let guide = document_guide(stage_config, &stage);
    let documents = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .filter(ProcurementDocument::stage.eq(&stage))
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
            workflowInfo => json!({ "mode": workflow["mode"], "name": workflow["name"] }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params((pr_number, stage)): Params<(String, String)>,
    Valid(input): Valid<UploadProcurementDocument>,
) -> laravel::Result<Redirect> {
    let procurement = find_procurement(&pr_number).await?;
    user.authorize(ProcurementDocumentPolicy::upload, &procurement).await?;
    let workflow = active_workflow(&procurement.procurement_mode).await?;
    let stage_config = workflow_stage(&workflow, &stage).ok_or_else(|| laravel::abort(403))?;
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
        phase_for_stage(&stage),
        stage,
        input.document_type,
        uploaded_at.format("%Y%m%d%H%M%S%f"),
        &hash[..7]
    );
    let mut document = create!(ProcurementDocument {
        procurement_id: procurement.id,
        document_type: &input.document_type,
        stage: &stage,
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
    }
    .dispatch()
    .await?
    .to_string();
    update!(document { job_id: Some(job_id) }).await?;

    Ok(Redirect::back())
}

async fn find_procurement(pr_number: &str) -> laravel::Result<Procurement> {
    Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))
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

fn document_guide(stage: &Value, stage_id: &str) -> Value {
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
    json!({
        "stage": stage_id,
        "is_optional": stage["optional"] == true,
        "is_repeatable": stage["repeatable"] == true,
        "stage_display_name": stage["name"],
        "phase": phase_for_stage(stage_id),
        "description": stage["description"],
        "counts": {
            "required_count": required_documents.len(),
            "optional_count": optional_documents.len(),
            "total_count": required_documents.len() + optional_documents.len(),
        },
        "required_documents": required_documents,
        "optional_documents": optional_documents,
    })
}

fn phase_for_stage(stage: &str) -> &'static str {
    match stage {
        "procurement_initiation" | "pre_procurement_conference" | "bidding_documents" => "pre-procurement",
        "contract_implementation" | "notice_to_proceed" | "contract_completion" => "post-procurement",
        _ => "procurement",
    }
}
