use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Procurement, ProcurementDocument, ProcurementDocumentCorrection, ProcurementPolicy, User};
use crate::services::blockchain_jobs::{self, JobSnapshot};

pub async fn status(
    Authenticated(user): Authenticated<User>,
    Params(job_id): Params<String>,
) -> laravel::Result<Json<Value>> {
    let cached = blockchain_jobs::get(&job_id).await?;
    let record = find_record(&job_id).await?;

    let procurement = match (&cached, &record) {
        (Some(snapshot), _) => Procurement::find_or_fail(snapshot.procurement_id).await?,
        (None, Some(record)) => record.procurement.clone(),
        (None, None) => return Err(laravel::abort(404)),
    };
    user.authorize(ProcurementPolicy::view, &procurement).await?;

    let snapshot = match (cached, record) {
        (Some(cached), Some(record))
            if cached.status != "retrying" && matches!(record.snapshot.status.as_str(), "done" | "failed") =>
        {
            record.snapshot
        }
        (Some(cached), _) => cached,
        (None, Some(record)) => record.snapshot,
        (None, None) => return Err(laravel::abort(404)),
    };

    Ok(Json(blockchain_jobs::payload(&snapshot)))
}

struct JobRecord {
    procurement: Procurement,
    snapshot: JobSnapshot,
}

async fn find_record(job_id: &str) -> laravel::Result<Option<JobRecord>> {
    if let Some(document) = ProcurementDocument::query()
        .filter(ProcurementDocument::job_id.eq(job_id))
        .first()
        .await?
    {
        let procurement = Procurement::find_or_fail(document.procurement_id).await?;
        let result = match document.blockchain_write_status.as_str() {
            "done" => Some(json!({
                "document_id": document.id,
                "filename": document.filename,
                "txid": document.txid,
            })),
            _ => None,
        };
        let error = match document.blockchain_write_status.as_str() {
            "failed" => document.blockchain_write_error.clone(),
            _ => None,
        };

        return Ok(Some(JobRecord {
            procurement,
            snapshot: JobSnapshot {
                status: document.blockchain_write_status.clone(),
                procurement_id: document.procurement_id,
                result,
                error,
            },
        }));
    }

    if let Some(correction) = ProcurementDocumentCorrection::query()
        .filter(ProcurementDocumentCorrection::job_id.eq(job_id))
        .first()
        .await?
    {
        let procurement = Procurement::find_or_fail(correction.procurement_id).await?;
        let result = match correction.blockchain_write_status.as_str() {
            "done" => Some(json!({
                "correction_id": correction.id,
                "txid": correction.txid,
                "corrected_metadata": correction.corrected_metadata,
            })),
            _ => None,
        };
        let error = match correction.blockchain_write_status.as_str() {
            "failed" => correction.blockchain_write_error.clone(),
            _ => None,
        };

        return Ok(Some(JobRecord {
            procurement,
            snapshot: JobSnapshot {
                status: correction.blockchain_write_status.clone(),
                procurement_id: correction.procurement_id,
                result,
                error,
            },
        }));
    }

    if let Some(procurement) = Procurement::query()
        .filter(Procurement::job_id.eq(job_id))
        .first()
        .await?
    {
        let result = match procurement.blockchain_write_status.as_str() {
            "done" => Some(json!({
                "pr_number": procurement.pr_number,
                "metadata_txid": procurement.metadata_txid,
                "status_txid": procurement.status_txid,
            })),
            _ => None,
        };
        let error = match procurement.blockchain_write_status.as_str() {
            "failed" => procurement.blockchain_write_error.clone(),
            _ => None,
        };

        return Ok(Some(JobRecord {
            procurement: procurement.clone(),
            snapshot: JobSnapshot {
                status: procurement.blockchain_write_status.clone(),
                procurement_id: procurement.id,
                result,
                error,
            },
        }));
    }

    Ok(None)
}
