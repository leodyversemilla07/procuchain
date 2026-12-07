use laravel::model::update;
use laravel::time::Dates;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{
    BlockchainFile, IntegrityViolationLog, Procurement, ProcurementArchive, ProcurementDocument,
    ProcurementDocumentCorrection, ProcurementEvent, ProcurementMetadataCorrection, ProcurementStage,
};
use crate::services::{
    blockchain_sync,
    integrity_verification::BlockchainVerificationIndex,
    multichain::MultiChain,
    record_hash::{self, RecordHash},
    streams,
};

pub struct RepairOutcome {
    pub restored: bool,
    pub message: &'static str,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct RepairCounts {
    pub restored: usize,
    pub failed: usize,
}

pub async fn restore_run(run_id: &str, actor_name: &str, multichain: &MultiChain) -> laravel::Result<RepairCounts> {
    let mut violations = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::verification_run_id.eq(Some(run_id.to_owned())))
        .filter(IntegrityViolationLog::recovery_status.eq("pending"))
        .order_by(IntegrityViolationLog::id.asc())
        .get()
        .await?;

    if violations.is_empty() {
        return Ok(RepairCounts::default());
    }
    if violations
        .iter()
        .all(|violation| !can_restore(violation) && violation.violation_type != "unauthorized_record")
    {
        for violation in &mut violations {
            record_failure(
                violation,
                "This violation requires manual review and cannot be automatically repaired.",
            )
            .await?;
        }
        return Ok(RepairCounts {
            restored: 0,
            failed: violations.len(),
        });
    }

    let mut index = BlockchainVerificationIndex::default();
    if let Err(error) = index
        .load_streams(
            multichain,
            &[
                "procurement.metadata",
                "procurement.status",
                "procurement.documents",
                "procurement.events",
                "procurement.corrections",
                "procurement.archive",
                "procurement.metadata.corrections",
                streams::FILE_METADATA,
            ],
        )
        .await
    {
        tracing::error!(run_id, %error, "Integrity repair chain index failed to load");
        for violation in &mut violations {
            record_failure(
                violation,
                "Blockchain verification could not complete; no records were deleted.",
            )
            .await?;
        }
        return Ok(RepairCounts {
            restored: 0,
            failed: violations.len(),
        });
    }

    let database_pr_count = Procurement::query().count().await? as usize;
    let chain_pr_count = index.pr_numbers("procurement.metadata").len();
    for violation in &violations {
        if violation.violation_type == "unauthorized_record" {
            delete_unauthorized_record(violation, &index, database_pr_count, chain_pr_count).await?;
        }
    }

    let sync_counts = match blockchain_sync::sync_all(multichain).await {
        Ok(counts) => serde_json::to_value(counts).map_err(|_| laravel::abort(500))?,
        Err(error) => {
            tracing::error!(run_id, %error, "Integrity verification repair sync failed");
            for violation in &mut violations {
                record_failure(
                    violation,
                    "Blockchain synchronization failed; the violation remains unresolved.",
                )
                .await?;
            }
            return Ok(RepairCounts {
                restored: 0,
                failed: violations.len(),
            });
        }
    };

    let mut counts = RepairCounts::default();
    for violation in &mut violations {
        if (can_restore(violation) || violation.violation_type == "unauthorized_record")
            && is_resolved(violation).await?
        {
            record_restoration(violation, actor_name, &sync_counts, multichain).await?;
            counts.restored += 1;
        } else {
            record_failure(
                violation,
                "Automatic synchronization did not resolve this violation; manual review is required.",
            )
            .await?;
            counts.failed += 1;
        }
    }

    Ok(counts)
}

pub async fn restore_violation(
    mut violation: IntegrityViolationLog,
    actor_name: &str,
    multichain: &MultiChain,
) -> laravel::Result<RepairOutcome> {
    if violation.recovery_status != "pending" {
        return Ok(RepairOutcome {
            restored: false,
            message: "This integrity violation has already been processed.",
        });
    }

    if !can_restore(&violation) {
        return Ok(RepairOutcome {
            restored: false,
            message: "This violation requires manual review and cannot be verified for automatic repair.",
        });
    }

    let sync_counts = match blockchain_sync::sync_all(multichain).await {
        Ok(counts) => serde_json::to_value(counts).map_err(|_| laravel::abort(500))?,
        Err(error) => {
            tracing::error!(violation_id = violation.id, %error, "Integrity repair blockchain sync failed");
            record_failure(
                &mut violation,
                "Blockchain synchronization failed; the violation remains unresolved.",
            )
            .await?;
            return Ok(RepairOutcome {
                restored: false,
                message: "Repair failed while synchronizing from the blockchain.",
            });
        }
    };

    if !is_resolved(&violation).await? {
        record_failure(
            &mut violation,
            "Blockchain synchronization completed, but the violation still reproduces.",
        )
        .await?;
        return Ok(RepairOutcome {
            restored: false,
            message: "Synchronization completed, but the integrity violation is still present.",
        });
    }

    record_restoration(&mut violation, actor_name, &sync_counts, multichain).await?;

    Ok(RepairOutcome {
        restored: true,
        message: "Integrity violation repaired from the blockchain and verified clean.",
    })
}

pub async fn restore_pr(pr_number: &str, actor_name: &str, multichain: &MultiChain) -> laravel::Result<RepairOutcome> {
    let mut violations = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::stream_key.eq(pr_number))
        .filter(IntegrityViolationLog::recovery_status.eq("pending"))
        .order_by(IntegrityViolationLog::id.asc())
        .get()
        .await?;

    if violations.is_empty() {
        return Ok(RepairOutcome {
            restored: false,
            message: "No pending integrity violations were found for this PR.",
        });
    }
    if violations.iter().any(|violation| !can_restore(violation)) {
        return Ok(RepairOutcome {
            restored: false,
            message: "This PR includes violation types requiring manual review; no records were changed.",
        });
    }

    let sync_counts = match blockchain_sync::sync_pr(multichain, pr_number).await {
        Ok(counts) => serde_json::to_value(counts).map_err(|_| laravel::abort(500))?,
        Err(error) => {
            tracing::error!(pr_number, %error, "Integrity repair blockchain sync failed");
            for violation in &mut violations {
                record_failure(
                    violation,
                    "Blockchain synchronization failed; the violation remains unresolved.",
                )
                .await?;
            }
            return Ok(RepairOutcome {
                restored: false,
                message: "Repair failed while synchronizing from the blockchain.",
            });
        }
    };

    let mut unresolved = false;
    for violation in &mut violations {
        if is_resolved(violation).await? {
            record_restoration(violation, actor_name, &sync_counts, multichain).await?;
        } else {
            record_failure(
                violation,
                "Blockchain synchronization completed, but the violation still reproduces.",
            )
            .await?;
            unresolved = true;
        }
    }

    Ok(if unresolved {
        RepairOutcome {
            restored: false,
            message: "Some integrity violations remain unresolved; review their audit records.",
        }
    } else {
        RepairOutcome {
            restored: true,
            message: "All pending integrity violations for this PR were repaired and verified clean.",
        }
    })
}

fn can_restore(violation: &IntegrityViolationLog) -> bool {
    matches!(
        violation.violation_type.as_str(),
        "row_deleted" | "hash_mismatch" | "content_mismatch" | "user_address_tampered"
    ) && (violation.violation_type == "row_deleted"
        || violation
            .field_differences
            .as_ref()
            .and_then(Value::as_array)
            .is_some_and(|differences| !differences.is_empty()))
}

async fn record_restoration(
    violation: &mut IntegrityViolationLog,
    actor_name: &str,
    sync_counts: &Value,
    multichain: &MultiChain,
) -> laravel::Result<()> {
    let recovered_at = laravel::now();
    let recovery_result = json!({
        "restored_by": actor_name,
        "restored_at": recovered_at,
        "sync_counts": sync_counts,
    });
    update!(violation {
        recovery_status: "restored",
        recovered_at: Some(recovered_at.clone()),
        recovery_result: Some(recovery_result.clone()),
    })
    .await?;

    let recovery_record = json!({
        "type": "recovery",
        "violation_id": violation.id,
        "violation_type": violation.violation_type,
        "stream": violation.stream,
        "stream_key": violation.stream_key,
        "txid": violation.txid,
        "violation_severity": violation.severity,
        "recovery_status": "restored",
        "recovery_result": recovery_result,
        "recovered_at": recovered_at,
        "detected_at": violation.created_at,
        "verification_run_id": violation.verification_run_id,
        "source": violation.source,
    });
    if let Err(error) = multichain
        .publish(
            "integrity.violations",
            &format!("recovery-{}", violation.id),
            json!({ "json": recovery_record }),
        )
        .await
    {
        tracing::warn!(violation_id = violation.id, %error, "Failed to publish integrity recovery record");
    }

    Ok(())
}

pub async fn is_resolved(violation: &IntegrityViolationLog) -> laravel::Result<bool> {
    if violation.violation_type == "hash_mismatch"
        && streams::canonical_name(&violation.stream) == streams::FILE_METADATA
    {
        return blockchain_file_hash_is_current(violation).await;
    }
    if violation.violation_type == "row_deleted" {
        return row_exists(violation).await;
    }
    if violation.violation_type == "unauthorized_record" {
        return unauthorized_record_is_absent(violation).await;
    }

    let Some(record) = record_value(violation).await? else {
        return Ok(false);
    };

    let Some(differences) = violation.field_differences.as_ref().and_then(Value::as_array) else {
        return Ok(false);
    };
    if differences.is_empty() {
        return Ok(false);
    }

    let resolved = differences.iter().all(|difference| {
        let Some(field) = difference.get("field").and_then(Value::as_str) else {
            return false;
        };
        let Some(expected) = difference.get("old_value") else {
            return false;
        };
        field_value(&record, field).is_some_and(|actual| values_match(actual, expected))
    });
    if !resolved {
        return Ok(false);
    }

    if matches!(
        violation.violation_type.as_str(),
        "hash_mismatch" | "content_mismatch" | "user_address_tampered"
    ) {
        return record_hash_is_current(violation).await;
    }

    Ok(true)
}

async fn record_hash_is_current(violation: &IntegrityViolationLog) -> laravel::Result<bool> {
    let Some(record_id) = violation.record_id else {
        return Ok(true);
    };

    Ok(match streams::canonical_name(&violation.stream) {
        "procurement.metadata" => Procurement::find(record_id)
            .await?
            .is_none_or(|record| hash_matches(&record, record.data_hash.as_deref())),
        "procurement.status" => ProcurementStage::find(record_id)
            .await?
            .is_none_or(|record| hash_matches(&record, record.data_hash.as_deref())),
        "procurement.documents" => ProcurementDocument::find(record_id)
            .await?
            .is_none_or(|record| hash_matches(&record, record.data_hash.as_deref())),
        "procurement.events" => ProcurementEvent::find(record_id)
            .await?
            .is_none_or(|record| hash_matches(&record, record.data_hash.as_deref())),
        "procurement.corrections" => ProcurementDocumentCorrection::find(record_id)
            .await?
            .is_none_or(|record| hash_matches(&record, record.data_hash.as_deref())),
        "procurement.archive" => ProcurementArchive::find(record_id)
            .await?
            .is_none_or(|record| hash_matches(&record, record.data_hash.as_deref())),
        "procurement.metadata.corrections" => ProcurementMetadataCorrection::find(record_id)
            .await?
            .is_none_or(|record| hash_matches(&record, record.data_hash.as_deref())),
        streams::FILE_METADATA => BlockchainFile::find(record_id)
            .await?
            .is_none_or(|record| hash_matches(&record, record.data_hash.as_deref())),
        _ => true,
    })
}

fn hash_matches<M: RecordHash>(record: &M, stored_hash: Option<&str>) -> bool {
    stored_hash.is_none_or(|stored| stored.is_empty() || stored == record.record_hash())
}

async fn delete_unauthorized_record(
    violation: &IntegrityViolationLog,
    index: &BlockchainVerificationIndex,
    database_pr_count: usize,
    chain_pr_count: usize,
) -> laravel::Result<()> {
    if chain_pr_count == 0 || (database_pr_count > 0 && chain_pr_count < (database_pr_count / 2).max(1)) {
        tracing::warn!(
            database_pr_count,
            chain_pr_count,
            "Integrity repair safety guard skipped unauthorized-record deletion"
        );
        return Ok(());
    }

    let Some(record_id) = violation.record_id else {
        return Ok(());
    };

    match streams::canonical_name(&violation.stream) {
        "procurement.metadata" => {
            let Some(record) = Procurement::find(record_id).await? else {
                return Ok(());
            };
            if index
                .pr_numbers("procurement.metadata")
                .contains(&record.pr_number.as_str())
            {
                return Ok(());
            }
            record.delete().await?;
        }
        "procurement.status" => {
            if index.txids("procurement.status").is_empty() {
                return Ok(());
            }
            let Some(record) = ProcurementStage::find(record_id).await? else {
                return Ok(());
            };
            if index.has_txid("procurement.status", record.txid.as_deref()) {
                return Ok(());
            }
            record.delete().await?;
        }
        "procurement.documents" => {
            if index.items("procurement.documents").is_empty() {
                return Ok(());
            }
            let Some(record) = ProcurementDocument::find(record_id).await? else {
                return Ok(());
            };
            if index.has_field_value("procurement.documents", "file_key", &record.file_key) {
                return Ok(());
            }
            record.delete().await?;
        }
        "procurement.events" => {
            if index.txids("procurement.events").is_empty() {
                return Ok(());
            }
            let Some(record) = ProcurementEvent::find(record_id).await? else {
                return Ok(());
            };
            if index.has_txid("procurement.events", record.txid.as_deref()) {
                return Ok(());
            }
            record.delete().await?;
        }
        "procurement.corrections" => {
            if index.txids("procurement.corrections").is_empty() {
                return Ok(());
            }
            let Some(record) = ProcurementDocumentCorrection::find(record_id).await? else {
                return Ok(());
            };
            if index.has_txid("procurement.corrections", record.txid.as_deref()) {
                return Ok(());
            }
            record.delete().await?;
        }
        "procurement.archive" => {
            if index.txids("procurement.archive").is_empty() {
                return Ok(());
            }
            let Some(record) = ProcurementArchive::find(record_id).await? else {
                return Ok(());
            };
            if index.has_txid("procurement.archive", record.txid.as_deref()) {
                return Ok(());
            }
            record.delete().await?;
        }
        "procurement.metadata.corrections" => {
            if index.txids("procurement.metadata.corrections").is_empty() {
                return Ok(());
            }
            let Some(record) = ProcurementMetadataCorrection::find(record_id).await? else {
                return Ok(());
            };
            if index.has_txid("procurement.metadata.corrections", record.txid.as_deref()) {
                return Ok(());
            }
            record.delete().await?;
        }
        streams::FILE_METADATA => {
            if index.items(streams::FILE_METADATA).is_empty() {
                return Ok(());
            }
            let Some(record) = BlockchainFile::find(record_id).await? else {
                return Ok(());
            };
            if index.has_field_value(streams::FILE_METADATA, "file_key", &record.file_key) {
                return Ok(());
            }
            record.delete().await?;
        }
        _ => {}
    }

    Ok(())
}

async fn unauthorized_record_is_absent(violation: &IntegrityViolationLog) -> laravel::Result<bool> {
    let Some(record_id) = violation.record_id else {
        return Ok(false);
    };

    Ok(match streams::canonical_name(&violation.stream) {
        "procurement.metadata" => Procurement::find(record_id).await?.is_none(),
        "procurement.status" => ProcurementStage::find(record_id).await?.is_none(),
        "procurement.documents" => ProcurementDocument::find(record_id).await?.is_none(),
        "procurement.events" => ProcurementEvent::find(record_id).await?.is_none(),
        "procurement.corrections" => ProcurementDocumentCorrection::find(record_id).await?.is_none(),
        "procurement.archive" => ProcurementArchive::find(record_id).await?.is_none(),
        "procurement.metadata.corrections" => ProcurementMetadataCorrection::find(record_id).await?.is_none(),
        streams::FILE_METADATA => BlockchainFile::find(record_id).await?.is_none(),
        _ => false,
    })
}

async fn blockchain_file_hash_is_current(violation: &IntegrityViolationLog) -> laravel::Result<bool> {
    let file = if let Some(record_id) = violation.record_id {
        BlockchainFile::find(record_id).await?
    } else {
        let file_key = violation
            .chain_snapshot
            .as_ref()
            .and_then(|snapshot| snapshot["file_key"].as_str())
            .unwrap_or(&violation.stream_key);
        BlockchainFile::query()
            .filter(BlockchainFile::file_key.eq(file_key))
            .first()
            .await?
    };
    let Some(file) = file else {
        return Ok(false);
    };

    let current_hash = record_hash::file_data_hash(
        &file.file_key,
        &file.filename,
        &file.mime_type,
        file.size,
        &file.hash,
        &file.storage_method,
    );
    Ok(file.data_hash.as_deref() == Some(&current_hash) && file.blockchain_hash.as_deref() == Some(&current_hash))
}

async fn row_exists(violation: &IntegrityViolationLog) -> laravel::Result<bool> {
    match streams::canonical_name(&violation.stream) {
        "procurement.metadata" => Ok(Procurement::query()
            .filter(Procurement::pr_number.eq(&violation.stream_key))
            .first()
            .await?
            .is_some()),
        "procurement.status" => {
            row_exists_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementStage::query()
                    .filter(ProcurementStage::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.documents" => {
            if let Some(file_key) = violation
                .chain_snapshot
                .as_ref()
                .and_then(|snapshot| snapshot["file_key"].as_str())
            {
                return ProcurementDocument::query()
                    .filter(ProcurementDocument::file_key.eq(file_key))
                    .exists()
                    .await;
            }
            row_exists_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementDocument::query()
                    .filter(ProcurementDocument::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.events" => {
            row_exists_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementEvent::query()
                    .filter(ProcurementEvent::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.corrections" => {
            row_exists_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementDocumentCorrection::query()
                    .filter(ProcurementDocumentCorrection::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.archive" => {
            row_exists_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementArchive::query()
                    .filter(ProcurementArchive::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.metadata.corrections" => {
            row_exists_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementMetadataCorrection::query()
                    .filter(ProcurementMetadataCorrection::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        streams::FILE_METADATA => {
            let file_key = violation
                .chain_snapshot
                .as_ref()
                .and_then(|snapshot| snapshot["file_key"].as_str())
                .unwrap_or(&violation.stream_key);
            Ok(BlockchainFile::query()
                .filter(BlockchainFile::file_key.eq(file_key))
                .first()
                .await?
                .is_some())
        }
        _ => Ok(false),
    }
}

async fn row_exists_by_txid<T, F, Fut>(txid: Option<&str>, find: F) -> laravel::Result<bool>
where
    F: FnOnce(&str) -> Fut,
    Fut: std::future::Future<Output = laravel::Result<Option<T>>>,
{
    let Some(txid) = txid else { return Ok(false) };
    Ok(find(txid).await?.is_some())
}

async fn record_value(violation: &IntegrityViolationLog) -> laravel::Result<Option<Value>> {
    match streams::canonical_name(&violation.stream) {
        "procurement.metadata" => {
            if let Some(id) = violation.record_id
                && let Some(record) = Procurement::find(id).await?
            {
                return to_value(record).map(Some);
            }
            Procurement::query()
                .filter(Procurement::pr_number.eq(&violation.stream_key))
                .first()
                .await?
                .map(to_value)
                .transpose()
        }
        "procurement.status" => {
            if let Some(id) = violation.record_id
                && let Some(record) = ProcurementStage::find(id).await?
            {
                return to_value(record).map(Some);
            }
            find_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementStage::query()
                    .filter(ProcurementStage::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.documents" => {
            if let Some(id) = violation.record_id
                && let Some(record) = ProcurementDocument::find(id).await?
            {
                return to_value(record).map(Some);
            }
            find_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementDocument::query()
                    .filter(ProcurementDocument::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.events" => {
            if let Some(id) = violation.record_id
                && let Some(record) = ProcurementEvent::find(id).await?
            {
                return to_value(record).map(Some);
            }
            find_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementEvent::query()
                    .filter(ProcurementEvent::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.corrections" => {
            if let Some(id) = violation.record_id
                && let Some(record) = ProcurementDocumentCorrection::find(id).await?
            {
                return to_value(record).map(Some);
            }
            find_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementDocumentCorrection::query()
                    .filter(ProcurementDocumentCorrection::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.archive" => {
            if let Some(id) = violation.record_id
                && let Some(record) = ProcurementArchive::find(id).await?
            {
                return to_value(record).map(Some);
            }
            find_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementArchive::query()
                    .filter(ProcurementArchive::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        "procurement.metadata.corrections" => {
            if let Some(id) = violation.record_id
                && let Some(record) = ProcurementMetadataCorrection::find(id).await?
            {
                return to_value(record).map(Some);
            }
            find_by_txid(violation.txid.as_deref(), |txid| {
                ProcurementMetadataCorrection::query()
                    .filter(ProcurementMetadataCorrection::txid.eq(Some(txid.to_owned())))
                    .first()
            })
            .await
        }
        streams::FILE_METADATA => {
            if let Some(id) = violation.record_id
                && let Some(record) = BlockchainFile::find(id).await?
            {
                return to_value(record).map(Some);
            }
            BlockchainFile::query()
                .filter(BlockchainFile::file_key.eq(&violation.stream_key))
                .first()
                .await?
                .map(to_value)
                .transpose()
        }
        _ => Ok(None),
    }
}

async fn find_by_txid<T, F, Fut>(txid: Option<&str>, find: F) -> laravel::Result<Option<Value>>
where
    T: Serialize,
    F: FnOnce(&str) -> Fut,
    Fut: std::future::Future<Output = laravel::Result<Option<T>>>,
{
    let Some(txid) = txid else { return Ok(None) };
    find(txid).await?.map(to_value).transpose()
}

fn to_value<T: Serialize>(record: T) -> laravel::Result<Value> {
    serde_json::to_value(record).map_err(|_| laravel::abort(500))
}

async fn record_failure(violation: &mut IntegrityViolationLog, reason: &str) -> laravel::Result<()> {
    update!(violation {
        recovery_status: "failed",
        recovery_result: Some(json!({ "error": reason })),
    })
    .await
}

fn field_value<'a>(record: &'a Value, field: &str) -> Option<&'a Value> {
    let aliases = match field {
        "funding_source" => "fund_source",
        "file_name" => "filename",
        _ => field,
    };
    record.pointer(&format!("/{}", aliases.split('.').collect::<Vec<_>>().join("/")))
}

fn values_match(left: &Value, right: &Value) -> bool {
    left == right
        || left
            .as_str()
            .zip(right.as_str())
            .is_some_and(|(left, right)| timestamps_match(left, right))
        || left
            .as_str()
            .and_then(|left| left.parse::<f64>().ok())
            .zip(right.as_f64())
            .is_some_and(|(left, right)| left == right)
        || right
            .as_str()
            .and_then(|right| right.parse::<f64>().ok())
            .zip(left.as_f64())
            .is_some_and(|(left, right)| left == right)
}

fn timestamps_match(left: &str, right: &str) -> bool {
    let (Ok(left), Ok(right)) = (
        left.parse::<laravel::time::Timestamp>(),
        right.parse::<laravel::time::Timestamp>(),
    ) else {
        return false;
    };

    left.format("%Y-%m-%dT%H:%M:%S") == right.format("%Y-%m-%dT%H:%M:%S")
}
