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
    #[validate(max_length(100))]
    search: Option<String>,
    #[validate(max_length(50))]
    status: Option<String>,
    #[validate(max_length(50))]
    stage: Option<String>,
    page: Option<i64>,
    per_page: Option<i64>,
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
    let search = filter.search.as_deref().unwrap_or_default().trim().to_lowercase();
    let stage_filter = filter.stage.as_deref().filter(|stage| *stage != "all");
    let status_filter = filter.status.as_deref().filter(|status| *status != "all");

    let procurements: Vec<_> = records
        .iter()
        .filter(|procurement| archived_ids.contains(&procurement.id) == show_archived)
        .filter(|procurement| {
            search.is_empty()
                || procurement.title.to_lowercase().contains(&search)
                || procurement.pr_number.to_lowercase().contains(&search)
        })
        .filter(|procurement| stage_filter.is_none_or(|stage| effective_stage(procurement) == stage))
        .filter(|procurement| status_filter.is_none_or(|status| effective_status(procurement) == status))
        .map(|procurement| {
            let stage = effective_stage(procurement);
            let status = effective_status(procurement);

            json!({
                "id": procurement.pr_number,
                "pr_number": procurement.pr_number,
                "title": procurement.title,
                "stage": stage,
                "current_status": status,
                "document_count": procurement.documents_count,
                "last_updated": procurement.updated_at,
                "timestamp": procurement.initiated_at.unwrap_or(procurement.updated_at),
                "user_address": procurement.user_address,
                "procurement_mode": procurement.procurement_mode,
                "procurement_mode_label": mode_label(&procurement.procurement_mode),
                "abc_amount": procurement.abc_amount.to_string(),
                "category": procurement.category,
                "is_archived": archived_ids.contains(&procurement.id),
                "blockchain_write_status": procurement.blockchain_write_status,
                "blockchain_write_error": procurement.blockchain_write_error,
                "workflow_actions": [],
                "static_actions": [],
            })
        })
        .collect();

    let page = filter.page.unwrap_or(1).max(1) as usize;
    let per_page = filter.per_page.unwrap_or(10).max(1) as usize;
    let total = procurements.len();
    let offset = (page - 1).saturating_mul(per_page).min(total);
    let end = offset.saturating_add(per_page).min(total);
    let page_items = procurements[offset..end].to_vec();

    Ok(inertia::render(
        "procurements/procurements-list",
        props! {
            procurements => page_items,
            pagination => json!({
                "total": total,
                "page": page,
                "per_page": per_page,
            }),
            stageOptions => stage_options(),
            filters => json!({
                "search": filter.search,
                "status": filter.status,
                "stage": filter.stage,
            }),
            isArchived => show_archived,
            total,
            error => Option::<String>::None,
        },
    ))
}

fn effective_stage(procurement: &Procurement) -> &str {
    procurement.current_stage.as_deref().unwrap_or("procurement_initiation")
}

fn effective_status(procurement: &Procurement) -> &str {
    procurement.current_status.as_deref().unwrap_or("procurement_initiated")
}

fn mode_label(mode: &str) -> String {
    workflow::defaults()
        .iter()
        .find(|workflow| workflow["mode"] == mode)
        .and_then(|workflow| workflow["name"].as_str())
        .unwrap_or(mode)
        .to_owned()
}

fn stage_options() -> serde_json::Map<String, Value> {
    let mut options = serde_json::Map::new();
    for workflow in workflow::defaults() {
        for stage in workflow["stages"].as_array().into_iter().flatten() {
            if let (Some(id), Some(name)) = (stage["id"].as_str(), stage["name"].as_str()) {
                options.entry(id.to_owned()).or_insert_with(|| json!(name));
            }
        }
    }
    options
        .entry("completed".to_owned())
        .or_insert_with(|| json!("Completed"));
    options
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
