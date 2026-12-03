use laravel::model::update;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{
    BlockchainFile, IntegrityViolationLog, Procurement, ProcurementArchive, ProcurementDocument,
    ProcurementDocumentCorrection, ProcurementEvent, ProcurementMetadataCorrection, ProcurementStage,
};
use crate::services::{blockchain_sync, multichain::MultiChain};

pub struct RepairOutcome {
    pub restored: bool,
    pub message: &'static str,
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

async fn is_resolved(violation: &IntegrityViolationLog) -> laravel::Result<bool> {
    if violation.violation_type == "row_deleted" {
        return row_exists(violation).await;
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

    Ok(differences.iter().all(|difference| {
        let Some(field) = difference.get("field").and_then(Value::as_str) else {
            return false;
        };
        let Some(expected) = difference.get("old_value") else {
            return false;
        };
        field_value(&record, field).is_some_and(|actual| values_match(actual, expected))
    }))
}

async fn row_exists(violation: &IntegrityViolationLog) -> laravel::Result<bool> {
    match violation.stream.as_str() {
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
        "File.metadata" => Ok(BlockchainFile::query()
            .filter(BlockchainFile::file_key.eq(&violation.stream_key))
            .first()
            .await?
            .is_some()),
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
    match violation.stream.as_str() {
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
        "File.metadata" => {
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
            .and_then(|left| left.parse::<f64>().ok())
            .zip(right.as_f64())
            .is_some_and(|(left, right)| left == right)
        || right
            .as_str()
            .and_then(|right| right.parse::<f64>().ok())
            .zip(left.as_f64())
            .is_some_and(|(left, right)| left == right)
}
