use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::time::tz::TimeZone;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

use crate::http::handlers::{document_downloads, pdf_viewer, procurement_corrections};
use crate::models::{
    Procurement, ProcurementArchive, ProcurementDocument, ProcurementDocumentCorrection, ProcurementEvent,
    ProcurementPolicy, ProcurementStage, User,
};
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
    sort: Option<ProcurementSort>,
    direction: Option<SortDirection>,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
enum ProcurementSort {
    #[default]
    LastUpdated,
    Title,
    Id,
    Stage,
    CurrentStatus,
    DocumentCount,
    ProcurementMode,
}

#[derive(Clone, Copy, Default, Deserialize, Serialize, laravel::Enum)]
#[serde(rename_all = "snake_case")]
enum SortDirection {
    Asc,
    #[default]
    Desc,
}

#[derive(Default, Serialize)]
struct ProcurementListSummary {
    in_progress: usize,
    completed: usize,
    documents: i64,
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
    let is_secretariat = user.has_role_name("bac_secretariat").await?;
    let role = if is_secretariat {
        Some("bac_secretariat")
    } else {
        user.role.as_deref()
    };
    if is_secretariat {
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
    records.retain(|procurement| {
        archived_ids.contains(&procurement.id) == show_archived
            && (search.is_empty()
                || procurement.title.to_lowercase().contains(&search)
                || procurement.pr_number.to_lowercase().contains(&search))
            && stage_filter.is_none_or(|stage| effective_stage(procurement) == stage)
            && status_filter.is_none_or(|status| effective_status(procurement) == status)
    });

    let sort = filter.sort.unwrap_or_default();
    let direction = filter.direction.unwrap_or_default();
    records.sort_by(|a, b| {
        let order = match sort {
            ProcurementSort::LastUpdated => a.updated_at.cmp(&b.updated_at),
            ProcurementSort::Title => a.title.to_lowercase().cmp(&b.title.to_lowercase()),
            ProcurementSort::Id => a.pr_number.cmp(&b.pr_number),
            ProcurementSort::Stage => effective_stage(a).cmp(effective_stage(b)),
            ProcurementSort::CurrentStatus => effective_status(a).cmp(effective_status(b)),
            ProcurementSort::DocumentCount => a.documents_count.cmp(&b.documents_count),
            ProcurementSort::ProcurementMode => a.procurement_mode.cmp(&b.procurement_mode),
        };
        match direction {
            SortDirection::Asc => order,
            SortDirection::Desc => order.reverse(),
        }
        .then_with(|| b.id.cmp(&a.id))
    });

    let mut summary = ProcurementListSummary::default();
    for procurement in &records {
        match effective_status(procurement) {
            "completed" | "completion_documents_uploaded" => summary.completed += 1,
            "procurement_submitted" => {}
            _ => summary.in_progress += 1,
        }
        summary.documents += i64::from(procurement.documents_count);
    }

    let total = records.len();
    let per_page = filter.per_page.unwrap_or(10).clamp(1, 9999) as usize;
    let page = (filter.page.unwrap_or(1).max(1) as usize).min(total.div_ceil(per_page).max(1));
    let workflows = workflow::active_workflows().await?;
    let page_items: Vec<_> = records
        .iter()
        .skip((page - 1) * per_page)
        .take(per_page)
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
                "is_archived": show_archived,
                "blockchain_write_status": procurement.blockchain_write_status,
                "blockchain_write_error": procurement.blockchain_write_error,
                "workflow_actions": workflow_actions(procurement, role, show_archived, &workflows),
                "static_actions": [],
            })
        })
        .collect();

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
                "sort": sort,
                "direction": direction,
            }),
            summary,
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

fn workflow_actions(procurement: &Procurement, role: Option<&str>, archived: bool, workflows: &[Value]) -> Vec<Value> {
    if archived || role != Some("bac_secretariat") || procurement.blockchain_write_status != "done" {
        return Vec::new();
    }

    let stage = effective_stage(procurement);
    let status = effective_status(procurement);
    if stage == "completed" || decision_pending(stage, status) {
        return Vec::new();
    }

    let Some(workflow) = workflows
        .iter()
        .find(|workflow| workflow["mode"] == procurement.procurement_mode)
    else {
        return Vec::new();
    };
    let Some(definition) = workflow["stages"]
        .as_array()
        .and_then(|stages| stages.iter().find(|definition| definition["id"] == stage))
    else {
        return Vec::new();
    };
    let phase = workflow::phase_for_stage(stage).slug;

    vec![json!({
        "type": "upload",
        "label": upload_label(stage)
            .map(str::to_owned)
            .unwrap_or_else(|| format!(
                "Upload {} Documents",
                definition["name"].as_str().unwrap_or(stage)
            )),
        "icon": "upload",
        "variant": "blue",
        "href": stage_path(&procurement.pr_number, stage, phase),
    })]
}

fn decision_pending(stage: &str, status: &str) -> bool {
    matches!(
        (stage, status),
        ("pre_procurement_conference", "procurement_submitted")
            | ("pre_bid_conference", "bidding_documents_published")
            | (
                "supplemental_bid_bulletin",
                "pre_bid_conference_completed" | "pre_bid_conference_skipped"
            )
    )
}

fn upload_label(stage: &str) -> Option<&'static str> {
    match stage {
        "procurement_initiation" => Some("Upload Procurement Initiation Documents"),
        "pre_procurement_conference" => Some("Upload Pre-Procurement Conference Documents"),
        "bidding_documents" => Some("Upload Bidding Documents"),
        "request_for_quotation" => Some("Upload Request for Quotation"),
        "pre_bid_conference" => Some("Upload Pre-Bid Conference Documents"),
        "supplemental_bid_bulletin" => Some("Upload Supplemental Bid Bulletin Documents"),
        "bid_opening" => Some("Upload Bid Opening Documents"),
        "abstract_of_quotations" => Some("Upload Abstract of Quotations"),
        "bid_evaluation" => Some("Upload Bid Evaluation Documents"),
        "post_qualification" => Some("Upload Post-Qualification Report"),
        "bac_resolution" => Some("Upload BAC Resolution Documents"),
        "notice_of_award" => Some("Upload Notice of Award"),
        "performance_bond_contract_and_po" => Some("Upload Performance Bond, Contract, and PO"),
        "notice_to_proceed" => Some("Upload Notice to Proceed"),
        "monitoring" => Some("Upload Monitoring Documents"),
        "completion" => Some("Upload Certificate of Completion"),
        _ => None,
    }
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
    let can_correct_procurement = user.can(ProcurementPolicy::correct, &procurement).await?;

    let stages = ProcurementStage::query()
        .filter(ProcurementStage::procurement_id.eq(procurement.id))
        .order_by(ProcurementStage::entered_at.asc())
        .get()
        .await?;
    let documents = ProcurementDocument::query()
        .filter(ProcurementDocument::procurement_id.eq(procurement.id))
        .filter(ProcurementDocument::is_active.eq(true))
        .order_by(ProcurementDocument::uploaded_at.desc())
        .order_by(ProcurementDocument::id.desc())
        .get()
        .await?;
    let events = ProcurementEvent::query()
        .filter(ProcurementEvent::procurement_id.eq(procurement.id))
        .order_by(ProcurementEvent::occurred_at.desc())
        .get()
        .await?;
    let document_corrections = ProcurementDocumentCorrection::query()
        .filter(ProcurementDocumentCorrection::procurement_id.eq(procurement.id))
        .order_by(ProcurementDocumentCorrection::corrected_at.desc())
        .order_by(ProcurementDocumentCorrection::id.desc())
        .get()
        .await?;
    let metadata_corrections = procurement_corrections::correction_history(procurement.id).await?;

    let workflow = workflow::active_workflows()
        .await?
        .into_iter()
        .find(|item| item["mode"] == procurement.procurement_mode);
    let stage_list = workflow
        .as_ref()
        .and_then(|workflow| workflow["stages"].as_array())
        .cloned()
        .unwrap_or_default();
    let current_stage = procurement.current_stage.as_deref().unwrap_or("procurement_initiation");
    let current_index = stage_list.iter().position(|stage| stage["id"] == current_stage);
    let current_definition = current_index.map(|index| &stage_list[index]);
    let workflow_stages: Vec<_> = stage_list
        .iter()
        .enumerate()
        .map(|(index, stage)| {
            let id = stage["id"].as_str().unwrap_or_default();
            json!({
                "value": id,
                "display_name": stage["name"],
                "url": stage_path(&procurement.pr_number, id, workflow::phase_for_stage(id).slug),
                "is_completed": current_index.is_some_and(|current| index < current),
                "is_current": id == current_stage,
                "is_optional": stage["optional"] == true,
            })
        })
        .collect();

    let latest_stage = stages.last();
    let activity_at = latest_stage
        .map(|stage| stage.entered_at)
        .or(procurement.initiated_at)
        .unwrap_or(procurement.updated_at);
    let created_at = procurement.initiated_at.unwrap_or(procurement.updated_at);
    let stage_formatted = current_definition
        .and_then(|stage| stage["name"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| title_case(current_stage));
    let stage_description = current_definition
        .and_then(|stage| stage["description"].as_str())
        .unwrap_or_default();
    let phase = workflow::phase_for_stage(current_stage);
    let phase_key = phase.key;
    let phase_display_name = phase.display_name;
    let status_formatted = title_case(procurement.current_status.as_deref().unwrap_or_default());
    let progress = current_index
        .map(|index| ((index + 1) as f64 / stage_list.len() as f64) * 100.0)
        .unwrap_or(0.0);

    let document_groups = document_groups(&documents, &document_corrections, &stage_list, current_stage)?;
    let document_count: usize = document_groups.iter().map(|group| group.documents.len()).sum();
    let has_current_stage_documents = document_groups.iter().any(|group| group.is_current);
    let timeline = timeline_days(&stages, &events, &stage_list);

    let corrections = metadata_corrections
        .iter()
        .map(procurement_corrections::correction_summary)
        .collect::<Vec<_>>();
    let latest_correction = metadata_corrections
        .first()
        .map(procurement_corrections::correction_summary);

    let procurement_payload = json!({
        "id": procurement.pr_number,
        "title": procurement.title,
        "status": {
            "stage": current_stage,
            "stage_formatted": stage_formatted,
            "stage_description": stage_description,
            "stage_order": current_index.map(|index| index + 1).unwrap_or(0),
            "current_status": procurement.current_status,
            "status_formatted": status_formatted,
            "timestamp": activity_at,
            "formatted_date": format_local(activity_at, "%b %-d, %Y, %-I:%M %p"),
            "formatted_date_only": format_local(activity_at, "%Y-%m-%d"),
            "pr_number": procurement.pr_number,
            "procurement_title": procurement.title,
            "user_address": procurement.user_address,
            "progress": progress,
            "total_stages": stage_list.len(),
            "phase": phase_key,
            "phase_display_name": phase_display_name,
        },
        "details": {
            "pr_number": procurement.pr_number,
            "app_reference": procurement.app_reference,
            "title": procurement.title,
            "description": procurement.description,
            "abc_amount": procurement.abc_amount.to_f64().unwrap_or_default(),
            "abc_amount_formatted": format_peso(procurement.abc_amount),
            "funding_source": procurement.fund_source,
            "category": procurement.category,
            "category_label": category_label(&procurement.category),
            "procurement_mode": procurement.procurement_mode,
            "procurement_mode_label": mode_label(&procurement.procurement_mode),
            "office": procurement.office,
            "end_user": procurement.end_user,
            "delivery_location": procurement.delivery_location,
            "delivery_date": procurement.delivery_date.map(|date| date.to_string()),
            "delivery_date_formatted": procurement.delivery_date.map(format_human_date),
            "delivery_term_days": procurement.delivery_term_days,
            "prepared_by": procurement.prepared_by,
            "bac_resolution_number": procurement.bac_resolution_number,
            "bac_resolution_date": procurement.bac_resolution_date.map(|date| date.to_string()),
            "bac_resolution_date_formatted": procurement.bac_resolution_date.map(format_human_date),
            "philgeps_reference": procurement.philgeps_reference,
            "philgeps_posting_date": procurement.philgeps_posting_date.map(|date| date.to_string()),
            "philgeps_posting_date_formatted": procurement.philgeps_posting_date.map(format_human_date),
            "approved_by": procurement.approved_by,
            "approval_date": procurement.approval_date.map(|date| date.to_string()),
            "approval_date_formatted": procurement.approval_date.map(format_human_date),
            "created_at": created_at,
            "created_at_formatted": format_local(created_at, "%b %-d, %Y, %-I:%M %p"),
        },
        "documents": {
            "groups": document_groups,
            "count": document_count,
            "has_current_stage_documents": has_current_stage_documents,
        },
        "timeline": timeline,
        "has_corrections": !metadata_corrections.is_empty(),
        "latest_correction": latest_correction,
        "corrections": corrections,
        "blockchain_write_status": procurement.blockchain_write_status,
        "blockchain_write_error": procurement.blockchain_write_error,
    });

    Ok(inertia::render(
        "procurements/show-procurement",
        props! {
            procurement => procurement_payload,
            canCorrectProcurement => can_correct_procurement,
            workflow => workflow
                .as_ref()
                .map(|workflow| json!({
                    "mode": workflow["mode"],
                    "name": workflow["name"],
                    "stages": workflow_stages,
                }))
                .unwrap_or(Value::Null),
        },
    ))
}

#[derive(Serialize)]
struct DocumentGroup<'a> {
    stage_id: &'a str,
    label: String,
    is_current: bool,
    documents: Vec<DocumentRow<'a>>,
}

#[derive(Serialize)]
struct DocumentRow<'a> {
    file_key: &'a str,
    name: String,
    hash: &'a str,
    file_size: String,
    uploaded_at: Timestamp,
    uploaded_at_label: String,
    viewer_url: String,
    download_url: String,
    txid: Option<&'a str>,
    document_type: &'a str,
    latest_correction: Option<Value>,
}

fn document_groups<'a>(
    documents: &'a [ProcurementDocument],
    corrections: &[ProcurementDocumentCorrection],
    stages: &[Value],
    current_stage: &str,
) -> laravel::Result<Vec<DocumentGroup<'a>>> {
    let mut latest_corrections = HashMap::new();
    for correction in corrections {
        latest_corrections
            .entry(correction.original_txid.as_str())
            .or_insert(correction);
    }

    let mut seen = HashSet::new();
    let mut groups = Vec::<DocumentGroup<'a>>::new();
    let mut group_indexes = HashMap::new();
    for document in documents {
        if !seen.insert(document.file_key.as_str()) {
            continue;
        }

        let stage = document.stage.as_str();
        let index = *group_indexes.entry(stage).or_insert_with(|| {
            let index = groups.len();
            groups.push(DocumentGroup {
                stage_id: stage,
                label: if stage.is_empty() {
                    "Unassigned stage".to_owned()
                } else {
                    stage_name(stages, stage)
                },
                is_current: stage == current_stage,
                documents: Vec::new(),
            });
            index
        });

        let file_key = document.file_key.as_str();
        let txid = document.txid.as_deref();
        groups[index].documents.push(DocumentRow {
            file_key,
            name: document_type_label(&document.document_type),
            hash: &document.hash,
            file_size: format_file_size(document.file_size),
            uploaded_at: document.uploaded_at,
            uploaded_at_label: format_local(document.uploaded_at, "%b %-d, %Y, %-I:%M %p"),
            viewer_url: route!(pdf_viewer::show, file_key)?,
            download_url: route!(document_downloads::show, file_key)?,
            txid,
            document_type: &document.document_type,
            latest_correction: txid
                .and_then(|txid| latest_corrections.get(txid))
                .map(|correction| procurement_corrections::document_correction_summary(correction)),
        });
    }

    groups.sort_by_key(|group| Reverse((group.is_current, stage_order(stages, group.stage_id))));
    Ok(groups)
}

#[derive(Serialize)]
struct TimelineDay {
    date: String,
    label: String,
    is_today: bool,
    entries: Vec<TimelineEntry>,
}

#[derive(Serialize)]
struct TimelineEntry {
    id: String,
    kind: TimelineKind,
    title: String,
    description: String,
    category: Option<String>,
    document_count: i32,
    timestamp: Timestamp,
    time: String,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum TimelineKind {
    StageChange,
    DocumentEvent,
    Correction,
    Event,
}

fn timeline_days(stages: &[ProcurementStage], events: &[ProcurementEvent], definitions: &[Value]) -> Vec<TimelineDay> {
    let today = format_local(laravel::now().timestamp(), "%Y-%m-%d");
    let mut days = BTreeMap::new();
    let stage_entries = stages.iter().rev().map(|stage| TimelineEntry {
        id: format!("stage-{}", stage.id),
        kind: TimelineKind::StageChange,
        title: stage_name(definitions, &stage.stage),
        description: format!("Stage update · {}", title_case(&stage.status)),
        category: None,
        document_count: 0,
        timestamp: stage.entered_at,
        time: format_local(stage.entered_at, "%H:%M:%S"),
    });
    let event_entries = events.iter().map(|event| TimelineEntry {
        id: format!("event-{}", event.id),
        kind: if event.document_count > 0 {
            TimelineKind::DocumentEvent
        } else if event.event_type == "correction" {
            TimelineKind::Correction
        } else {
            TimelineKind::Event
        },
        title: event_type_label(&event.event_type),
        description: event.details.clone(),
        category: (!event.category.is_empty() && event.category != "stage_transition")
            .then(|| title_case(&event.category)),
        document_count: event.document_count,
        timestamp: event.occurred_at,
        time: format_local(event.occurred_at, "%H:%M:%S"),
    });

    for entry in stage_entries.chain(event_entries) {
        let date = format_local(entry.timestamp, "%Y-%m-%d");
        days.entry(date.clone())
            .or_insert_with(|| TimelineDay {
                is_today: date == today,
                date,
                label: format_local(entry.timestamp, "%B %-d, %Y"),
                entries: Vec::new(),
            })
            .entries
            .push(entry);
    }

    days.into_values()
        .rev()
        .map(|mut day| {
            day.entries.sort_by_key(|entry| Reverse(entry.timestamp));
            day
        })
        .collect()
}

fn title_case(value: &str) -> String {
    value
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn stage_name(stages: &[Value], stage: &str) -> String {
    stages
        .iter()
        .find(|definition| definition["id"] == stage)
        .and_then(|definition| definition["name"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| title_case(stage))
}

fn stage_order(stages: &[Value], stage: &str) -> usize {
    stages
        .iter()
        .position(|definition| definition["id"] == stage)
        .map_or(0, |index| index + 1)
}

fn stage_path(pr_number: &str, stage: &str, phase: &str) -> String {
    if stage == "procurement_initiation" {
        return format!("/bac-secretariat/procurement/{pr_number}/{stage}");
    }

    format!("/bac-secretariat/{phase}/{pr_number}/{stage}")
}

fn category_label(category: &str) -> &'static str {
    match category {
        "goods" => "Goods",
        "services" => "General Support Services",
        "infrastructure_projects" => "Infrastructure Projects",
        "consulting_services" => "Consulting Services",
        _ => "Unknown",
    }
}

fn document_type_label(document_type: &str) -> String {
    workflow::document_types()
        .iter()
        .find(|document| document["value"] == document_type)
        .and_then(|document| document["display_name"].as_str())
        .map(str::to_owned)
        .unwrap_or_else(|| title_case(document_type))
}

fn event_type_label(event_type: &str) -> String {
    match event_type {
        "document_upload" | "document_uploaded" => "Document Uploaded".to_owned(),
        "document_verified" => "Document Verified".to_owned(),
        "document_rejected" => "Document Rejected".to_owned(),
        "stage_completed" => "Stage Completed".to_owned(),
        "stage_transition" => "Stage Transition".to_owned(),
        "phase_transition" => "Phase Transition".to_owned(),
        "procurement_created" => "Procurement Created".to_owned(),
        "procurement_completed" => "Procurement Completed".to_owned(),
        _ => title_case(event_type),
    }
}

fn format_local(timestamp: Timestamp, format: &str) -> String {
    timestamp
        .to_zoned_datetime(TimeZone::system())
        .strftime(format)
        .to_string()
}

fn format_human_date(date: Date) -> String {
    date.strftime("%b %-d, %Y").to_string()
}

fn format_peso(amount: Decimal) -> String {
    let formatted = format!("{:.2}", amount.to_f64().unwrap_or_default().abs());
    let (whole, fraction) = formatted.split_once('.').unwrap_or((&formatted, "00"));

    let mut grouped = String::new();
    for (index, character) in whole.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(character);
    }

    let grouped = grouped.chars().rev().collect::<String>();
    let sign = if amount.to_f64().unwrap_or_default() < 0.0 {
        "-"
    } else {
        ""
    };
    format!("₱ {sign}{grouped}.{fraction}")
}

fn format_file_size(bytes: i64) -> String {
    if bytes < 0 {
        return "N/A".to_owned();
    }
    if bytes == 0 {
        return "0 B".to_owned();
    }

    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut index = (bytes as f64).log(1024.0).floor() as usize;
    index = index.min(units.len() - 1);
    let decimals = match index {
        0 | 1 => 0,
        _ => 1,
    };
    let size = (bytes as f64) / 1024_f64.powi(index as i32);
    format!("{size:.decimals$} {}", units[index])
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
