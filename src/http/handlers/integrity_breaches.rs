use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::cache;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::jobs::run_integrity_verification::RunIntegrityVerification;
use crate::models::{
    BlockchainFile, IntegrityViolationLog, IntegrityViolationLogPolicy, Procurement, ProcurementArchive,
    ProcurementDocument, ProcurementDocumentCorrection, ProcurementEvent, ProcurementMetadataCorrection,
    ProcurementStage, User,
};
use crate::services::multichain::MultiChain;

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
    let verification_status = verification_status(actor.id).await?;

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
            verificationStatus => verification_status,
        },
    ))
}

pub async fn verify_and_repair(Authenticated(actor): Authenticated<User>) -> laravel::Result<Redirect> {
    actor.authorize(IntegrityViolationLogPolicy::repair, ()).await?;

    let cache_key = verification_cache_key(actor.id);
    let active_key = format!("{cache_key}:active");
    if !cache::add(&active_key, true, 30.minutes()).await? {
        return Ok(Redirect::back().with("error", "An integrity verification is already in progress."));
    }

    let run_id = laravel::str::uuid().to_string();
    cache::put(&cache_key, json!({ "status": "queued", "run_id": run_id }), 1.hour()).await?;

    if let Err(error) = (RunIntegrityVerification {
        cache_key: cache_key.clone(),
        active_key: active_key.clone(),
        run_id: run_id.clone(),
        actor_name: actor.name,
        auto_repair: true,
    })
    .dispatch()
    .await
    {
        cache::put(
            &cache_key,
            json!({
                "status": "failed",
                "run_id": run_id,
                "error": "Verification could not be queued. Please try again.",
            }),
            1.hour(),
        )
        .await?;
        cache::forget(&active_key).await?;
        return Err(error);
    }

    Ok(Redirect::back().with("status", "Integrity verification and repair started."))
}

pub async fn verify_status(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(IntegrityViolationLogPolicy::view_any, ()).await?;
    Ok(Json(verification_status(actor.id).await?))
}

async fn verification_status(user_id: i64) -> laravel::Result<Value> {
    let key = verification_cache_key(user_id);
    let status: Option<Value> = cache::get(&key).await?;
    let status = status.unwrap_or_else(|| json!({ "status": "idle" }));
    if matches!(status["status"].as_str(), Some("completed" | "failed")) {
        cache::forget(&key).await?;
    }

    Ok(status)
}

fn verification_cache_key(user_id: i64) -> String {
    format!("integrity:verification:{user_id}")
}

pub async fn mirror_status(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(IntegrityViolationLogPolicy::view_any, ()).await?;

    let procurements = Procurement::query().count().await?;
    let stages = ProcurementStage::query().count().await?;
    let documents = ProcurementDocument::query().count().await?;
    let events = ProcurementEvent::query().count().await?;
    let corrections = ProcurementDocumentCorrection::query().count().await?;
    let archives = ProcurementArchive::query().count().await?;
    let metadata_corrections = ProcurementMetadataCorrection::query().count().await?;
    let files = BlockchainFile::query().count().await?;
    let total_records =
        procurements + stages + documents + events + corrections + archives + metadata_corrections + files;

    let pending = IntegrityViolationLog::query().filter(IntegrityViolationLog::recovery_status.eq("pending"));
    let unresolved_breaches = pending.clone().count().await?;
    let violation_types = pending.pluck(IntegrityViolationLog::violation_type).await?;
    let breach_counts = violation_types
        .into_iter()
        .fold(BTreeMap::<String, usize>::new(), |mut counts, kind| {
            *counts.entry(kind).or_default() += 1;
            counts
        });
    let last_audit = IntegrityViolationLog::query()
        .order_by(IntegrityViolationLog::created_at.desc())
        .order_by(IntegrityViolationLog::id.desc())
        .first()
        .await?;
    let last_audit_at = last_audit.map(|log| log.created_at);

    Ok(Json(json!({
        "total_records": total_records,
        "unresolved_breaches": unresolved_breaches,
        "last_sync": Option::<String>::None,
        "last_verified": last_audit_at,
        "last_audit_run": last_audit_at,
        "pending_repairs": unresolved_breaches,
        "stream_counts": {
            "procurement.metadata": procurements,
            "procurement.status": stages,
            "procurement.documents": documents,
            "procurement.events": events,
            "procurement.corrections": corrections,
            "procurement.archive": archives,
            "procurement.metadata.corrections": metadata_corrections,
            "file.metadata": files,
        },
        "breach_counts": breach_counts,
    })))
}

pub async fn show(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Params(id): Params<i64>,
) -> laravel::Result<Page> {
    actor.authorize(IntegrityViolationLogPolicy::view_any, ()).await?;

    let Some(log) = IntegrityViolationLog::find(id).await? else {
        return Ok(inertia::render(
            "admin/breach-detail",
            props! {
                breachId => id,
                breach => Option::<serde_json::Value>::None,
                canRepair => false,
                error => Some("Breach not found.".to_owned()),
            },
        ));
    };

    let blockchain_data = if let Some(txid) = log.txid.as_deref() {
        match multichain
            .list_stream_key_items_from(&log.stream, &log.stream_key, true, 100, 0, true)
            .await
        {
            Ok(items) => items
                .iter()
                .find(|item| item["txid"].as_str() == Some(txid))
                .or_else(|| items.last())
                .and_then(|item| item["data"]["json"].as_object().map(|_| &item["data"]["json"]))
                .cloned(),
            Err(error) => {
                tracing::warn!(breach_id = id, %error, "Failed to fetch integrity breach source data");
                None
            }
        }
    } else {
        None
    };

    let supported_type = matches!(
        log.violation_type.as_str(),
        "row_deleted" | "hash_mismatch" | "content_mismatch" | "user_address_tampered"
    );
    let has_differences = log
        .field_differences
        .as_ref()
        .and_then(serde_json::Value::as_array)
        .is_some_and(|differences| !differences.is_empty());
    let can_repair = supported_type && (log.violation_type == "row_deleted" || has_differences);
    let breach = serde_json::json!({
        "id": log.id,
        "stream": log.stream,
        "stream_key": log.stream_key,
        "txid": log.txid,
        "violation_type": log.violation_type,
        "severity": log.severity,
        "database_snapshot": log.mirror_snapshot,
        "blockchain_snapshot": log.chain_snapshot,
        "field_differences": log.field_differences,
        "recovery_status": log.recovery_status,
        "created_at": log.created_at,
        "blockchain_data": blockchain_data,
    });

    Ok(inertia::render(
        "admin/breach-detail",
        props! {
            breachId => id,
            breach,
            canRepair => can_repair,
            error => Option::<String>::None,
        },
    ))
}

#[laravel::query]
pub struct IntegrityAuditFilters {
    #[validate(one_of(
        "hash_mismatch",
        "content_mismatch",
        "unauthorized_publisher",
        "row_deleted",
        "user_address_tampered",
        "unauthorized_record"
    ))]
    violation_type: Option<String>,
    #[validate(max_length(255))]
    stream_key: Option<String>,
    #[validate(max_length(36))]
    verification_run_id: Option<String>,
    #[validate(one_of("critical", "high", "medium", "low"))]
    severity: Option<String>,
    #[validate(one_of("pending", "restored", "failed", "skipped"))]
    recovery_status: Option<String>,
    #[validate(one_of("scheduled", "manual", "read_time"))]
    source: Option<String>,
}

pub async fn audit_index(
    Authenticated(actor): Authenticated<User>,
    Query(filters): Query<IntegrityAuditFilters>,
) -> laravel::Result<Page> {
    actor.authorize(IntegrityViolationLogPolicy::view_any, ()).await?;

    let mut query = IntegrityViolationLog::query();
    if let Some(violation_type) = filters.violation_type.as_deref() {
        query = query.filter(IntegrityViolationLog::violation_type.eq(violation_type));
    }
    if let Some(stream_key) = filters.stream_key.as_deref() {
        query = query.filter(IntegrityViolationLog::stream_key.eq(stream_key));
    }
    if let Some(run_id) = filters.verification_run_id.as_deref() {
        query = query.filter(IntegrityViolationLog::verification_run_id.eq(Some(run_id.to_owned())));
    }
    if let Some(severity) = filters.severity.as_deref() {
        query = query.filter(IntegrityViolationLog::severity.eq(severity));
    }
    if let Some(status) = filters.recovery_status.as_deref() {
        query = query.filter(IntegrityViolationLog::recovery_status.eq(status));
    }
    if let Some(source) = filters.source.as_deref() {
        query = query.filter(IntegrityViolationLog::source.eq(source));
    }

    let logs = query
        .order_by(IntegrityViolationLog::created_at.desc())
        .order_by(IntegrityViolationLog::id.desc())
        .paginate(50)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "admin/integrity-audit-logs",
        props! {
            logs,
            filters => json!({
                "violation_type": filters.violation_type,
                "stream_key": filters.stream_key,
                "verification_run_id": filters.verification_run_id,
                "severity": filters.severity,
                "recovery_status": filters.recovery_status,
                "source": filters.source,
            }),
            violationTypes => json!({
                "hash_mismatch": "Hash Mismatch",
                "content_mismatch": "Content Mismatch",
                "unauthorized_publisher": "Unauthorized Publisher",
                "row_deleted": "Row Deleted",
                "user_address_tampered": "User Address Tampered",
                "unauthorized_record": "Unauthorized Record",
            }),
            recoveryStatuses => json!({
                "pending": "Pending",
                "restored": "Restored",
                "failed": "Failed",
                "skipped": "Skipped",
            }),
            severityLevels => json!({
                "critical": "Critical",
                "high": "High",
                "medium": "Medium",
                "low": "Low",
            }),
            sources => json!({
                "scheduled": "Scheduled",
                "manual": "Manual",
                "read_time": "Read time",
            }),
        },
    ))
}

pub async fn verification_report(
    Authenticated(actor): Authenticated<User>,
    Params(run_id): Params<String>,
) -> laravel::Result<Page> {
    actor.authorize(IntegrityViolationLogPolicy::view_any, ()).await?;

    let violations = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::verification_run_id.eq(Some(run_id.clone())))
        .order_by(IntegrityViolationLog::severity.desc())
        .order_by(IntegrityViolationLog::created_at.desc())
        .order_by(IntegrityViolationLog::id.desc())
        .get()
        .await?;
    let mut by_type = BTreeMap::<String, usize>::new();
    for violation in &violations {
        *by_type.entry(violation.violation_type.clone()).or_default() += 1;
    }

    let summary = json!({
        "total_violations": violations.len(),
        "critical": violations.iter().filter(|item| item.severity == "critical").count(),
        "high": violations.iter().filter(|item| item.severity == "high").count(),
        "medium": violations.iter().filter(|item| item.severity == "medium").count(),
        "low": violations.iter().filter(|item| item.severity == "low").count(),
        "restored": violations.iter().filter(|item| item.recovery_status == "restored").count(),
        "pending": violations.iter().filter(|item| item.recovery_status == "pending").count(),
        "by_type": by_type,
    });
    let report = json!({
        "run_id": run_id,
        "summary": summary,
        "violations": violations,
    });

    Ok(inertia::render(
        "admin/verification-report",
        props! { runId => run_id, report },
    ))
}

pub async fn audit_show(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Page> {
    actor.authorize(IntegrityViolationLogPolicy::view_any, ()).await?;
    let log = IntegrityViolationLog::find_or_fail(id).await?;
    let supported_type = matches!(
        log.violation_type.as_str(),
        "row_deleted" | "hash_mismatch" | "content_mismatch" | "user_address_tampered"
    );
    let has_differences = log
        .field_differences
        .as_ref()
        .and_then(serde_json::Value::as_array)
        .is_some_and(|differences| !differences.is_empty());
    let can_repair = supported_type && (log.violation_type == "row_deleted" || has_differences);

    Ok(inertia::render(
        "admin/integrity-audit-log-detail",
        props! { log, canRepair => can_repair },
    ))
}
