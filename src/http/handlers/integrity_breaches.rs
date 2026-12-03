use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{IntegrityViolationLog, IntegrityViolationLogPolicy, User};

#[laravel::query]
pub struct IntegrityBreachFilters {
    #[validate(one_of(
        "hash_mismatch",
        "content_mismatch",
        "unauthorized_publisher",
        "row_deleted",
        "user_address_tampered",
        "unauthorized_record"
    ))]
    violation_type: Option<String>,
    #[validate(one_of(
        "procurement.metadata",
        "procurement.status",
        "procurement.documents",
        "procurement.events",
        "procurement.corrections",
        "procurement.metadata.corrections",
        "procurement.archive"
    ))]
    stream: Option<String>,
    #[validate(one_of("pending", "restored", "failed", "skipped"))]
    status: Option<String>,
    #[validate(max_length(64))]
    pr_number: Option<String>,
}

pub async fn index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<IntegrityBreachFilters>,
) -> laravel::Result<Page> {
    actor.authorize(IntegrityViolationLogPolicy::view_any, ()).await?;

    let status = filters.status.as_deref().unwrap_or("pending");
    let mut query = IntegrityViolationLog::query().filter(IntegrityViolationLog::recovery_status.eq(status));
    if let Some(violation_type) = filters.violation_type.as_deref() {
        query = query.filter(IntegrityViolationLog::violation_type.eq(violation_type));
    }
    if let Some(stream) = filters.stream.as_deref() {
        query = query.filter(IntegrityViolationLog::stream.eq(stream));
    }
    if let Some(pr_number) = filters.pr_number.as_deref() {
        query = query.filter(IntegrityViolationLog::stream_key.eq(pr_number));
    }

    let breaches = query
        .clone()
        .order_by(IntegrityViolationLog::created_at.desc())
        .order_by(IntegrityViolationLog::id.desc())
        .paginate(20)
        .await?
        .with_query_string();
    let active = IntegrityViolationLog::query().filter(IntegrityViolationLog::recovery_status.eq("pending"));
    let total = active.clone().count().await?;
    let critical = active
        .clone()
        .filter(IntegrityViolationLog::severity.eq("critical"))
        .count()
        .await?;
    let high = active
        .filter(IntegrityViolationLog::severity.eq("high"))
        .count()
        .await?;

    Ok(inertia::render(
        "admin/integrity-breaches",
        props! {
            breaches,
            filters => json!({
                "violation_type": filters.violation_type,
                "stream": filters.stream,
                "status": filters.status,
                "pr_number": filters.pr_number,
            }),
            breachTypes => json!({
                "hash_mismatch": "Hash Mismatch",
                "content_mismatch": "Content Mismatch",
                "unauthorized_publisher": "Unauthorized Publisher",
                "row_deleted": "Row Deleted",
                "user_address_tampered": "User Address Tampered",
                "unauthorized_record": "Unauthorized Record",
            }),
            streams => json!({
                "procurement.metadata": "Procurement Metadata",
                "procurement.status": "Procurement Status",
                "procurement.documents": "Procurement Documents",
                "procurement.events": "Procurement Events",
                "procurement.corrections": "Procurement Corrections",
                "procurement.metadata.corrections": "Procurement Metadata Corrections",
                "procurement.archive": "Procurement Archive",
            }),
            stats => json!({
                "total": total,
                "unresolved": total,
                "critical": critical,
                "high": high,
            }),
            verificationStatus => json!({ "status": "idle" }),
        },
    ))
}
