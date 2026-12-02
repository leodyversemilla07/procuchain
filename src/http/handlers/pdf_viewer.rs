use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::models::{DocumentViewLog, Procurement, ProcurementDocument, ProcurementDocumentPolicy, User};
use crate::services::workflow;

pub async fn show(Authenticated(user): Authenticated<User>, Params(file_key): Params<String>) -> laravel::Result<Page> {
    let document = ProcurementDocument::query()
        .filter(ProcurementDocument::file_key.eq(&file_key))
        .filter(ProcurementDocument::is_active.eq(true))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let procurement = Procurement::find_or_fail(document.procurement_id).await?;
    user.authorize(ProcurementDocumentPolicy::view, &procurement).await?;

    let view_stats = view_stats(&file_key).await?;
    let recent_views = recent_views(&file_key).await?;
    let stage = workflow::stage_definition(&procurement.procurement_mode, &document.stage);
    let stage_display = stage
        .and_then(|stage| stage["name"].as_str())
        .unwrap_or(&document.stage);
    let phase = stage.and_then(|stage| stage["phase"].as_str()).unwrap_or("procurement");
    let phase_display = stage
        .and_then(|stage| stage["phase_display_name"].as_str())
        .unwrap_or("Procurement");
    let document_data = json!({
        "id": document.id,
        "pr_number": procurement.pr_number,
        "procurement_title": procurement.title,
        "document_type": document.document_type,
        "document_type_display": document_type_label(&document.document_type),
        "stage": document.stage,
        "stage_display": stage_display,
        "file_size": document.file_size,
        "timestamp": document.uploaded_at.format("%b %-d, %Y %-I:%M %p"),
        "hash": document.hash,
        "blockchain_txid": document.txid,
        "user_address": document
            .user_address
            .or(procurement.user_address)
            .unwrap_or_else(|| "no-blockchain-address".to_owned()),
        "current_status": procurement.current_status,
        "phase": phase,
        "phase_display_name": phase_display,
    });
    let pdf_url = format!("/files/{file_key}");

    Ok(inertia::render(
        "documents/pdf-viewer",
        props! {
            document => document_data,
            fileKey => file_key,
            pdfUrl => pdf_url,
            viewStats => view_stats,
            recentViews => recent_views,
        },
    ))
}

async fn view_stats(file_key: &str) -> laravel::Result<Value> {
    let now = laravel::now();
    let query = DocumentViewLog::query().filter(DocumentViewLog::file_key.eq(file_key));
    let total_views = query.clone().count().await?;
    let today_views = query
        .clone()
        .filter(DocumentViewLog::viewed_at.is_today())
        .count()
        .await?;
    let week_views = query
        .clone()
        .filter(DocumentViewLog::viewed_at.ge(now.minus(1.week()).timestamp()))
        .count()
        .await?;
    let month_views = query
        .clone()
        .filter(DocumentViewLog::viewed_at.ge(now.minus(1.month()).timestamp()))
        .count()
        .await?;
    let unique_viewers: Option<i64> = db::table("document_views")
        .filter(col("file_key").eq(file_key))
        .select((col("user_id").count_distinct().alias("unique_viewers"),))
        .value("unique_viewers")
        .await?;
    let role_rows: Vec<(Option<String>, i64)> = db::table("document_views as views")
        .join("users as viewers", col("viewers.id").eq(col("views.user_id")))
        .filter(col("views.file_key").eq(file_key))
        .select(("viewers.role", col("views.id").count().alias("view_count")))
        .group_by(["viewers.role"])
        .get()
        .await?;
    let views_by_role: serde_json::Map<String, Value> = role_rows
        .into_iter()
        .map(|(role, count)| (role.unwrap_or_else(|| "guest".to_owned()), json!(count)))
        .collect();
    let day_rows: Vec<(Date, i64)> = db::table("document_views")
        .filter(col("file_key").eq(file_key) & col("viewed_at").ge(now.minus(30.days()).timestamp()))
        .select((
            col("viewed_at").date().alias("view_date"),
            col("id").count().alias("views"),
        ))
        .group_by(["view_date"])
        .order_by("view_date")
        .get()
        .await?;
    let views_by_day: serde_json::Map<String, Value> = day_rows
        .into_iter()
        .map(|(date, count)| (date.to_string(), json!(count)))
        .collect();
    let first_viewed = query
        .clone()
        .order_by(DocumentViewLog::viewed_at.asc())
        .first()
        .await?
        .map(|view| view.viewed_at.format("%b %-d, %Y %-I:%M %p"));
    let last_viewed = query
        .order_by(DocumentViewLog::viewed_at.desc())
        .first()
        .await?
        .map(|view| view.viewed_at.format("%b %-d, %Y %-I:%M %p"));

    Ok(json!({
        "total_views": total_views,
        "unique_viewers": unique_viewers.unwrap_or_default(),
        "today_views": today_views,
        "week_views": week_views,
        "month_views": month_views,
        "views_by_role": views_by_role,
        "views_by_day": views_by_day,
        "first_viewed": first_viewed,
        "last_viewed": last_viewed,
    }))
}

async fn recent_views(file_key: &str) -> laravel::Result<Vec<Value>> {
    let views = DocumentViewLog::query()
        .filter(DocumentViewLog::file_key.eq(file_key))
        .order_by(DocumentViewLog::viewed_at.desc())
        .limit(20)
        .get()
        .await?;
    let mut recent = Vec::with_capacity(views.len());

    for view in views {
        let viewer = User::find(view.user_id).await?;
        let (name, role, user_address) = viewer
            .map(|viewer| {
                (
                    viewer.name,
                    viewer.role.unwrap_or_else(|| "guest".to_owned()),
                    viewer
                        .blockchain_address
                        .unwrap_or_else(|| "no-blockchain-address".to_owned()),
                )
            })
            .unwrap_or_else(|| {
                (
                    "Deleted user".to_owned(),
                    "guest".to_owned(),
                    "no-blockchain-address".to_owned(),
                )
            });
        recent.push(json!({
            "id": view.id,
            "user": { "name": name, "role": role },
            "viewed_at": view.viewed_at.format("%b %-d, %Y %-I:%M %p"),
            "viewed_at_human": view.viewed_at.for_humans(),
            "ip_address": view.ip_address,
            "view_duration": view.view_duration,
            "user_address": user_address,
        }));
    }

    Ok(recent)
}

fn document_type_label(document_type: &str) -> String {
    let document_types: Value = serde_json::from_str(include_str!("document-types.json")).unwrap_or_default();
    document_types
        .as_array()
        .and_then(|types| types.iter().find(|item| item["value"] == document_type))
        .and_then(|item| item["display_name"].as_str())
        .unwrap_or(document_type)
        .to_owned()
}
