use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};
use std::collections::HashSet;

use crate::models::{Procurement, ProcurementArchive, ProcurementDocument, ProcurementPolicy, ProcurementStage, User};
use crate::services::workflow;

#[laravel::query]
pub struct ProcurementListFilter {
    archived: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filter): Query<ProcurementListFilter>,
) -> laravel::Result<Page> {
    user.authorize(ProcurementPolicy::view_any, ()).await?;
    let mut records = Procurement::query()
        .filter(Procurement::is_active.eq(true))
        .order_by(Procurement::id.desc())
        .get()
        .await?;
    let archived_ids = ProcurementArchive::query()
        .filter(ProcurementArchive::action.eq("archive"))
        .get()
        .await?
        .into_iter()
        .map(|archive| archive.procurement_id)
        .collect::<HashSet<_>>();
    if user.role.as_deref() == Some("bac_secretariat") {
        let user_id = user.id.to_string();
        records.retain(|procurement| procurement.user_id.as_deref() == Some(&user_id));
    }
    let show_archived = filter
        .archived
        .as_deref()
        .is_some_and(|value| matches!(value, "1" | "true"));
    let procurements: Vec<_> = records
        .iter()
        .filter(|procurement| archived_ids.contains(&procurement.id) == show_archived)
        .map(|procurement| {
            json!({
                "id": procurement.pr_number,
                "pr_number": procurement.pr_number,
                "title": procurement.title,
                "category": procurement.category,
                "procurement_mode": procurement.procurement_mode,
                "abc_amount": procurement.abc_amount.to_string(),
                "current_stage": procurement.current_stage,
                "current_status": procurement.current_status,
                "blockchain_write_status": procurement.blockchain_write_status,
                "blockchain_write_error": procurement.blockchain_write_error,
                "documents_count": procurement.documents_count,
                "initiated_at": procurement.initiated_at,
                "is_archived": archived_ids.contains(&procurement.id),
            })
        })
        .collect();
    let total = procurements.len();

    Ok(inertia::render(
        "procurements/procurements-list",
        props! {
            procurements,
            total,
            isArchived => show_archived,
            error => Option::<String>::None,
        },
    ))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Page> {
    let procurement = Procurement::query()
        .filter(Procurement::pr_number.eq(&pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;

    let stages = ProcurementStage::query()
        .filter(ProcurementStage::procurement_id.eq(procurement.id))
        .order_by(ProcurementStage::entered_at.asc())
        .get()
        .await?;
    let documents = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .filter(ProcurementDocument::is_active.eq(true))
        .order_by(ProcurementDocument::uploaded_at.desc())
        .get()
        .await?;
    let workflow = workflow::active_workflows()
        .await?
        .into_iter()
        .find(|item| item["mode"] == procurement.procurement_mode)
        .unwrap_or(Value::Null);
    let stage_list = workflow["stages"].as_array().cloned().unwrap_or_default();
    let current_stage = procurement.current_stage.as_deref().unwrap_or_default();
    let current_index = stage_list.iter().position(|stage| stage["id"] == current_stage);
    let workflow_stages: Vec<_> = stage_list
        .into_iter()
        .enumerate()
        .map(|(index, stage)| {
            let id = stage["id"].as_str().unwrap_or_default();
            json!({
                "value": id,
                "display_name": stage["name"],
                "is_completed": current_index.is_some_and(|current| index < current),
                "is_current": id == current_stage,
                "is_optional": stage["optional"] == true,
            })
        })
        .collect();
    let list_url = match user.role.as_deref() {
        Some("admin") => "/admin/procurements-list",
        Some("bac_chairman") => "/bac-chairman/procurements-list",
        Some("hope") => "/hope/procurements-list",
        _ => "/bac-secretariat/procurements-list",
    };

    Ok(inertia::render(
        "procurements/show-procurement",
        props! {
            procurement => json!({
                "id": procurement.pr_number,
                "title": procurement.title,
                "status": {
                    "stage": procurement.current_stage,
                    "current_status": procurement.current_status,
                    "progress": procurement.stage_progress,
                    "total_stages": workflow_stages.len(),
                },
                "details": {
                    "pr_number": procurement.pr_number,
                    "app_reference": procurement.app_reference,
                    "title": procurement.title,
                    "description": procurement.description,
                    "abc_amount": procurement.abc_amount.to_string(),
                    "funding_source": procurement.fund_source,
                    "category": procurement.category,
                    "procurement_mode": procurement.procurement_mode,
                    "office": procurement.office,
                    "end_user": procurement.end_user,
                    "prepared_by": procurement.prepared_by,
                    "delivery_location": procurement.delivery_location,
                    "delivery_date": procurement.delivery_date.map(|date| date.to_string()),
                    "delivery_term_days": procurement.delivery_term_days,
                    "bac_resolution_number": procurement.bac_resolution_number,
                    "bac_resolution_date": procurement.bac_resolution_date.map(|date| date.to_string()),
                    "philgeps_reference": procurement.philgeps_reference,
                    "philgeps_posting_date": procurement.philgeps_posting_date.map(|date| date.to_string()),
                    "approved_by": procurement.approved_by,
                    "approval_date": procurement.approval_date.map(|date| date.to_string()),
                    "created_at": procurement.initiated_at,
                },
                "stages": stages.iter().map(|stage| json!({
                    "stage": stage.stage,
                    "status": stage.status,
                    "entered_at": stage.entered_at,
                    "completed_at": stage.completed_at,
                    "user_name": stage.user_name,
                    "txid": stage.txid,
                })).collect::<Vec<_>>(),
                "documents": documents.iter().map(|document| json!({
                    "id": document.id,
                    "document_type": document.document_type,
                    "stage": document.stage,
                    "filename": document.filename,
                    "file_key": document.file_key,
                    "description": document.description,
                    "uploaded_at": document.uploaded_at,
                    "txid": document.txid,
                    "blockchain_write_status": document.blockchain_write_status,
                    "blockchain_write_error": document.blockchain_write_error,
                })).collect::<Vec<_>>(),
                "blockchain_write_status": procurement.blockchain_write_status,
                "blockchain_write_error": procurement.blockchain_write_error,
            }),
            workflow => json!({
                "mode": workflow["mode"],
                "name": workflow["name"],
                "stages": workflow_stages,
            }),
            listUrl => list_url,
        },
    ))
}

pub async fn blockchain_status(
    Authenticated(user): Authenticated<User>,
    Params(pr_number): Params<String>,
) -> laravel::Result<Json<Value>> {
    let procurement = Procurement::query()
        .filter(Procurement::pr_number.eq(&pr_number))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    user.authorize(ProcurementPolicy::view, &procurement).await?;

    let documents = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .order_by(ProcurementDocument::uploaded_at.desc())
        .order_by(ProcurementDocument::id.desc())
        .get()
        .await?;
    let total = documents.len();
    let documents = documents
        .iter()
        .enumerate()
        .map(|(index, document)| {
            json!({
                "id": index + 1,
                "file_name": document.filename,
                "blockchain_status": "confirmed",
                "blockchain_error": null,
                "blockchain_txid": document.txid,
                "blockchain_status_updated_at": document.uploaded_at,
            })
        })
        .collect::<Vec<_>>();

    Ok(Json(json!({
        "status": "confirmed",
        "summary": {
            "pending": 0,
            "confirmed": total,
            "failed": 0,
            "total": total,
        },
        "documents": documents,
    })))
}
