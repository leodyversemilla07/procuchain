use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{InvalidInput, Valid};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::jobs::publish_procurement_document_correction::PublishProcurementDocumentCorrection;
use crate::models::{
    Procurement, ProcurementDocument, ProcurementDocumentCorrection, ProcurementDocumentCorrectionPolicy, User,
};
use crate::services::{audit_logs, blockchain_jobs};

#[laravel::input]
#[validate(authenticated)]
pub struct CorrectProcurementDocument {
    #[validate(required, min_length(10), max_length(1000))]
    correction_reason: String,
    #[validate(required, one_of(["replace", "invalidate"]))]
    correction_type: String,
    #[validate(mimes("pdf"), max_kilobytes(51200))]
    corrected_file: Option<UploadedFile>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(txid): Params<String>,
    Valid(input): Valid<CorrectProcurementDocument>,
) -> laravel::Result<Redirect> {
    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::txid.eq(&txid))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let procurement = Procurement::query()
        .filter(Procurement::id.eq(document.procurement_id))
        .first_or_fail()
        .await?;
    user.authorize(ProcurementDocumentCorrectionPolicy::create, &procurement)
        .await?;

    let mut errors = InvalidInput::new();
    if input.correction_type == "replace" && input.corrected_file.is_none() {
        errors.add(
            "corrected_file",
            "A corrected PDF is required when replacing a document.",
        );
    }
    if input.correction_type == "invalidate" && input.corrected_file.is_some() {
        errors.add("corrected_file", "Do not upload a file when invalidating a document.");
    }
    if !errors.is_empty() {
        return Err(errors.into());
    }

    let corrected_at = laravel::now();
    let correction_type = if input.correction_type == "replace" {
        "document_correction"
    } else {
        "status_correction"
    };
    let mut corrected_file_path = None;
    let mut corrected_filename = None;
    let mut corrected_mime_type = None;
    let mut corrected_file_size = None;
    let mut corrected_file_hash = None;
    let mut corrected_file_key = None;

    if let Some(file) = input.corrected_file {
        let bytes = file.bytes().await?;
        if bytes.is_empty() {
            return Err(InvalidInput::new()
                .with("corrected_file", "The corrected PDF is empty.")
                .into());
        }
        let mut digest = Sha256::new();
        digest.update(&bytes);
        let hash = format!("{:x}", digest.finalize());
        let filename: String = file.client_name().chars().take(255).collect();
        let mime_type = file.content_type().map(str::to_owned);
        let storage_path = file.store("temp/blockchain-uploads").await?;
        let file_key = format!(
            "{}/corrected_documents/{}_{}_{}.pdf",
            procurement.pr_number,
            document.id,
            corrected_at.format("%Y%m%d%H%M%S%f"),
            &hash[..7]
        );
        corrected_file_path = Some(storage_path);
        corrected_filename = Some(filename);
        corrected_mime_type = mime_type;
        corrected_file_size = Some(bytes.len() as i64);
        corrected_file_hash = Some(hash);
        corrected_file_key = Some(file_key);
    }

    let action = input.correction_type;
    let mut correction = create!(ProcurementDocumentCorrection {
        procurement_id: procurement.id,
        correction_type,
        action: &action,
        reason: &input.correction_reason,
        original_txid: &txid,
        original_document_hash: &document.hash,
        corrected_by: &user.name,
        user_address: user.blockchain_address.as_deref(),
        txid: None::<String>,
        corrected_metadata: None::<Value>,
        blockchain_write_status: "pending",
        blockchain_write_error: None::<String>,
        job_id: None::<String>,
        corrected_at,
        ..
    })
    .await?;
    let pr_number = procurement.pr_number.clone();
    let procurement_id = procurement.id;
    let correction_reason = input.correction_reason.clone();
    let job_id = PublishProcurementDocumentCorrection {
        procurement,
        correction: correction.clone(),
        corrected_file_path,
        corrected_filename,
        corrected_mime_type,
        corrected_file_size,
        corrected_file_hash,
        corrected_file_key,
        user_id: Some(user.id),
    }
    .dispatch()
    .await?
    .expect("non-unique jobs are always queued")
    .to_string();
    update!(correction {
        job_id: Some(job_id.clone())
    })
    .await?;
    if let Err(error) = blockchain_jobs::start(&job_id, procurement_id).await {
        tracing::warn!(%error, %job_id, "Failed to initialize blockchain job status");
    }
    audit_logs::record(
        "document.corrected",
        Some("document"),
        Some(&document.id.to_string()),
        Some(serde_json::json!({"hash": document.hash, "txid": txid})),
        Some(serde_json::json!({
            "action": action,
            "reason": correction_reason,
            "job_id": job_id,
            "procurement": pr_number,
        })),
    )
    .await;

    Ok(Redirect::back().with(
        "status",
        "Document correction submitted successfully. The blockchain write will complete in the background.",
    ))
}

pub async fn history(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Json<Vec<ProcurementDocumentCorrection>>> {
    let procurement = Procurement::query()
        .filter(Procurement::pr_number.eq(&pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(ProcurementDocumentCorrectionPolicy::create, &procurement)
        .await?;

    let corrections = ProcurementDocumentCorrection::query()
        .filter(ProcurementDocumentCorrection::procurement_id.eq(procurement.id))
        .filter(ProcurementDocumentCorrection::blockchain_write_status.eq("done"))
        .order_by(ProcurementDocumentCorrection::corrected_at.desc())
        .order_by(ProcurementDocumentCorrection::id.desc())
        .get()
        .await?;
    Ok(Json(corrections))
}

pub async fn check(
    Authenticated(user): Authenticated<User>,
    Params(txid): Params<String>,
) -> laravel::Result<Json<Value>> {
    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::txid.eq(&txid))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let procurement = Procurement::query()
        .filter(Procurement::id.eq(document.procurement_id))
        .first_or_fail()
        .await?;
    user.authorize(ProcurementDocumentCorrectionPolicy::create, &procurement)
        .await?;
    let correction = ProcurementDocumentCorrection::query()
        .filter(ProcurementDocumentCorrection::original_txid.eq(&txid))
        .order_by(ProcurementDocumentCorrection::corrected_at.desc())
        .first()
        .await?;
    Ok(Json(serde_json::json!({
        "success": true,
        "has_correction": correction.is_some(),
        "correction": correction,
    })))
}
