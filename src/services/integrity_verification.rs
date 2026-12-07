use std::collections::{BTreeMap, HashMap, HashSet};

use laravel::model::{create, update};
use laravel::time::Dates;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{
    BlockchainFile, IntegrityViolationLog, Procurement, ProcurementArchive, ProcurementDocument,
    ProcurementDocumentCorrection, ProcurementEvent, ProcurementMetadataCorrection, ProcurementStage,
};
use crate::services::{integrity_notifications, multichain::MultiChain, record_hash::RecordHash, streams};

const ITEM_LIMIT: u64 = 10_000;
const OPERATIONAL_FIELDS: &[&str] = &[
    "id",
    "created_at",
    "updated_at",
    "deleted_at",
    "last_verified_at",
    "is_blockchain_verified",
    "has_breach",
    "data_hash",
    "blockchain_hash",
];

pub fn project_payload(table: &str, chain: &Value, procurement_id: Option<i64>) -> Value {
    let mut projected = chain.clone();
    let Some(data) = projected.as_object_mut() else {
        return projected;
    };

    match table {
        "procurements" => {
            alias(data, "funding_source", "fund_source");
            alias(data, "created_at", "initiated_at");
            data.remove("current_status");
            data.remove("status");
        }
        "procurement_stages" => {
            alias(data, "current_status", "status");
            alias(data, "timestamp", "entered_at");
            add_procurement_id(data, procurement_id);
        }
        "procurement_documents" => {
            alias(data, "file_name", "filename");
            alias(data, "timestamp", "uploaded_at");
            add_procurement_id(data, procurement_id);
        }
        "procurement_events" => {
            alias(data, "timestamp", "occurred_at");
            add_procurement_id(data, procurement_id);
        }
        "procurement_corrections" => {
            alias(data, "timestamp", "corrected_at");
            add_procurement_id(data, procurement_id);
        }
        "procurement_archives" => {
            alias(data, "timestamp", "archived_at");
            add_procurement_id(data, procurement_id);
        }
        "procurement_metadata_corrections" => {
            alias(data, "timestamp", "corrected_at");
            add_procurement_id(data, procurement_id);
        }
        "Files" => {}
        _ => {}
    }

    projected
}

fn alias(data: &mut serde_json::Map<String, Value>, source: &str, target: &str) {
    if !data.contains_key(target)
        && let Some(value) = data.get(source).cloned()
    {
        data.insert(target.to_owned(), value);
    }
}

fn add_procurement_id(data: &mut serde_json::Map<String, Value>, procurement_id: Option<i64>) {
    if !data.contains_key("procurement_id")
        && let Some(id) = procurement_id
    {
        data.insert("procurement_id".to_owned(), Value::from(id));
    }
}

pub fn compare_records(mirror: &Value, chain: &Value) -> Vec<Value> {
    let (Some(mirror), Some(chain)) = (mirror.as_object(), chain.as_object()) else {
        return Vec::new();
    };

    chain
        .iter()
        .filter_map(|(field, chain_value)| {
            if OPERATIONAL_FIELDS.contains(&field.as_str()) {
                return None;
            }

            let mirror_value = mirror.get(field)?;
            if values_match(chain_value, mirror_value) {
                None
            } else {
                Some(serde_json::json!({
                    "field": field,
                    "old_value": chain_value,
                    "new_value": mirror_value,
                }))
            }
        })
        .collect()
}

fn split_user_address(differences: Vec<Value>) -> (Vec<Value>, Vec<Value>) {
    let mut address = Vec::new();
    let mut content = Vec::new();
    for difference in differences {
        if difference["field"] == "user_address" {
            address.push(difference);
        } else {
            content.push(difference);
        }
    }

    (address, content)
}

fn values_match(left: &Value, right: &Value) -> bool {
    if left == right || (left.is_null() && right == "") || (right.is_null() && left == "") {
        return true;
    }

    if let (Some(left), Some(right)) = (left.as_str(), right.as_str())
        && let (Some(left), Some(right)) = (timestamp_to_seconds(left), timestamp_to_seconds(right))
        && left == right
    {
        return true;
    }

    numeric_value(left)
        .zip(numeric_value(right))
        .is_some_and(|(left, right)| left == right)
}

fn timestamp_to_seconds(value: &str) -> Option<String> {
    let timestamp = value.parse::<laravel::time::Timestamp>().ok()?;
    Some(timestamp.format("%Y-%m-%dT%H:%M:%S").to_string())
}

fn numeric_value(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .or_else(|| value.as_str().and_then(|value| value.parse().ok()))
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct VerificationCounts {
    pub verified: usize,
    pub violations: BTreeMap<String, usize>,
}

pub async fn verify_procurements(
    multichain: &MultiChain,
    run_id: &str,
    source: &str,
) -> laravel::Result<VerificationCounts> {
    let mut index = BlockchainVerificationIndex::default();
    index.load_stream(multichain, "procurement.metadata").await?;
    verify_procurements_indexed(&index, run_id, source, None).await
}

async fn verify_procurements_indexed(
    index: &BlockchainVerificationIndex,
    run_id: &str,
    source: &str,
    pr_number: Option<&str>,
) -> laravel::Result<VerificationCounts> {
    let procurements = scoped_procurements(pr_number).await?;
    let mirror_pr_numbers: HashSet<_> = procurements.iter().map(|record| record.pr_number.clone()).collect();
    let mut counts = VerificationCounts::default();

    for procurement in procurements {
        counts.verified += 1;

        let mut mirror = procurement.blockchain_metadata();
        if let Some(fields) = mirror.as_object_mut() {
            let initiated_at = fields.remove("created_at").unwrap_or(Value::Null);
            fields.insert("initiated_at".to_owned(), initiated_at);
            fields.remove("status");
        }
        let chain_item = index
            .items_by_pr_number("procurement.metadata", &procurement.pr_number)
            .into_iter()
            .last();
        let Some(chain_item) = chain_item else {
            let txid = procurement.metadata_txid.clone();
            record_violation(ViolationData {
                run_id,
                source,
                stream: "procurement.metadata",
                stream_key: &procurement.pr_number,
                txid: txid.as_deref(),
                record_id: Some(procurement.id),
                kind: "unauthorized_record",
                mirror_snapshot: Some(&mirror),
                chain_snapshot: None,
                field_differences: None,
            })
            .await?;
            count_violation(&mut counts, "unauthorized_record");
            apply_record_verification(
                "procurement.metadata",
                &procurement.pr_number,
                txid.as_deref(),
                Some(procurement.id),
            )
            .await?;
            continue;
        };

        let chain_txid = chain_item["txid"].as_str();
        let chain = item_json(chain_item);
        let Some(chain) = chain else {
            continue;
        };
        let mut differences = Vec::new();
        if !index.has_txid("procurement.metadata", procurement.metadata_txid.as_deref()) {
            record_violation(ViolationData {
                run_id,
                source,
                stream: "procurement.metadata",
                stream_key: &procurement.pr_number,
                txid: procurement.metadata_txid.as_deref(),
                record_id: Some(procurement.id),
                kind: "unauthorized_record",
                mirror_snapshot: Some(&mirror),
                chain_snapshot: None,
                field_differences: None,
            })
            .await?;
            count_violation(&mut counts, "unauthorized_record");
        }

        let projected = project_payload("procurements", &chain, None);
        differences.extend(compare_records(&mirror, &projected));
        let stored_hash = procurement.data_hash.clone().filter(|value| !value.is_empty());
        if let Some(stored_hash) = stored_hash
            && stored_hash != procurement.record_hash()
        {
            if differences.is_empty() {
                refresh_record_hash("procurements", procurement.id, &procurement.record_hash()).await?;
                resolve_pending_hash_mismatches(
                    "procurement.metadata",
                    &procurement.pr_number,
                    procurement.metadata_txid.as_deref(),
                    Some(procurement.id),
                )
                .await?;
            } else {
                let hash_differences = Value::Array(differences.clone());
                record_violation(ViolationData {
                    run_id,
                    source,
                    stream: "procurement.metadata",
                    stream_key: &procurement.pr_number,
                    txid: chain_txid,
                    record_id: Some(procurement.id),
                    kind: "hash_mismatch",
                    mirror_snapshot: Some(&mirror),
                    chain_snapshot: Some(&chain),
                    field_differences: Some(&hash_differences),
                })
                .await?;
                count_violation(&mut counts, "hash_mismatch");
                apply_record_verification(
                    "procurement.metadata",
                    &procurement.pr_number,
                    procurement.metadata_txid.as_deref(),
                    Some(procurement.id),
                )
                .await?;
                continue;
            }
        }
        if procurement.metadata_txid.as_deref() != chain_txid {
            differences.push(json!({
                "field": "txid",
                "old_value": chain_txid,
                "new_value": procurement.metadata_txid,
            }));
        }

        let (address_differences, differences) = split_user_address(differences);
        if address_differences.is_empty() && differences.is_empty() {
            resolve_pending_content_mismatches(
                "procurement.metadata",
                &procurement.pr_number,
                procurement.metadata_txid.as_deref(),
                Some(procurement.id),
            )
            .await?;
        }

        if !address_differences.is_empty() {
            let address_differences = Value::Array(address_differences);
            record_violation(ViolationData {
                run_id,
                source,
                stream: "procurement.metadata",
                stream_key: &procurement.pr_number,
                txid: chain_txid,
                record_id: Some(procurement.id),
                kind: "user_address_tampered",
                mirror_snapshot: Some(&mirror),
                chain_snapshot: Some(&chain),
                field_differences: Some(&address_differences),
            })
            .await?;
            count_violation(&mut counts, "user_address_tampered");
        }
        if !differences.is_empty() {
            let differences = Value::Array(differences);
            record_violation(ViolationData {
                run_id,
                source,
                stream: "procurement.metadata",
                stream_key: &procurement.pr_number,
                txid: chain_txid,
                record_id: Some(procurement.id),
                kind: "content_mismatch",
                mirror_snapshot: Some(&mirror),
                chain_snapshot: Some(&chain),
                field_differences: Some(&differences),
            })
            .await?;
            count_violation(&mut counts, "content_mismatch");
        }
        apply_record_verification(
            "procurement.metadata",
            &procurement.pr_number,
            procurement.metadata_txid.as_deref(),
            Some(procurement.id),
        )
        .await?;
    }

    let mut reported_pr_numbers = HashSet::new();
    for item in index.items("procurement.metadata") {
        let Some(chain) = item_json(item) else {
            continue;
        };
        if let Some(scope) = pr_number
            && chain["pr_number"].as_str() != Some(scope)
        {
            continue;
        }
        let Some(pr_number) = chain["pr_number"].as_str().filter(|value| !value.is_empty()) else {
            continue;
        };
        if mirror_pr_numbers.contains(pr_number) || !reported_pr_numbers.insert(pr_number.to_owned()) {
            continue;
        }

        record_violation(ViolationData {
            run_id,
            source,
            stream: "procurement.metadata",
            stream_key: pr_number,
            txid: item["txid"].as_str(),
            record_id: None,
            kind: "row_deleted",
            mirror_snapshot: None,
            chain_snapshot: Some(&chain),
            field_differences: None,
        })
        .await?;
        count_violation(&mut counts, "row_deleted");
    }

    Ok(counts)
}

async fn verify_latest_procurement_status(
    index: &BlockchainVerificationIndex,
    run_id: &str,
    source: &str,
    pr_number: Option<&str>,
    counts: &mut VerificationCounts,
) -> laravel::Result<()> {
    let mut procurements = scoped_procurements(pr_number).await?;

    for procurement in &mut procurements {
        let Some(chain) = index.latest_json_by_pr_number("procurement.status", &procurement.pr_number) else {
            continue;
        };
        let mut differences = Vec::new();
        for (field, mirror_value) in [
            ("current_status", procurement.current_status.as_deref()),
            ("current_stage", procurement.current_stage.as_deref()),
        ] {
            let chain_value = &chain[field];
            if !chain_value.is_null() && !values_match(chain_value, &json!(mirror_value)) {
                differences.push(json!({
                    "field": field,
                    "old_value": chain_value,
                    "new_value": mirror_value,
                }));
            }
        }
        let status_txid = procurement.status_txid.as_deref().or(procurement.txid.as_deref());
        if differences.is_empty() {
            resolve_pending_content_mismatches(
                "procurement.metadata",
                &procurement.pr_number,
                status_txid,
                Some(procurement.id),
            )
            .await?;
        } else {
            let mirror = serde_json::to_value(&*procurement).map_err(|_| laravel::abort(500))?;
            let differences = Value::Array(differences);
            record_violation(ViolationData {
                run_id,
                source,
                stream: "procurement.metadata",
                stream_key: &procurement.pr_number,
                txid: status_txid,
                record_id: Some(procurement.id),
                kind: "content_mismatch",
                mirror_snapshot: Some(&mirror),
                chain_snapshot: Some(&chain),
                field_differences: Some(&differences),
            })
            .await?;
            count_violation(counts, "content_mismatch");
        }

        apply_record_verification(
            "procurement.metadata",
            &procurement.pr_number,
            status_txid,
            Some(procurement.id),
        )
        .await?;
    }

    Ok(())
}

pub async fn verify_all(multichain: &MultiChain, run_id: &str, source: &str) -> laravel::Result<VerificationCounts> {
    verify_scoped(multichain, run_id, source, None).await
}

pub async fn verify_pr(
    multichain: &MultiChain,
    run_id: &str,
    source: &str,
    pr_number: &str,
) -> laravel::Result<VerificationCounts> {
    verify_scoped(multichain, run_id, source, Some(pr_number)).await
}

#[derive(Debug, Default)]
pub struct VerificationReport {
    pub total_violations: usize,
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub restored: usize,
    pub failed: usize,
    pub pending: usize,
    pub by_type: BTreeMap<String, usize>,
    pub violations: Vec<IntegrityViolationLog>,
}

pub async fn generate_report(run_id: &str) -> laravel::Result<VerificationReport> {
    let violations = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::verification_run_id.eq(Some(run_id.to_owned())))
        .order_by(IntegrityViolationLog::severity.desc())
        .order_by(IntegrityViolationLog::created_at.desc())
        .order_by(IntegrityViolationLog::id.desc())
        .get()
        .await?;

    let mut report = VerificationReport {
        total_violations: violations.len(),
        violations,
        ..VerificationReport::default()
    };
    for violation in &report.violations {
        match violation.severity.as_str() {
            "critical" => report.critical += 1,
            "high" => report.high += 1,
            "medium" => report.medium += 1,
            "low" => report.low += 1,
            _ => {}
        }
        match violation.recovery_status.as_str() {
            "restored" => report.restored += 1,
            "failed" => report.failed += 1,
            "pending" => report.pending += 1,
            _ => {}
        }
        *report.by_type.entry(violation.violation_type.clone()).or_default() += 1;
    }

    Ok(report)
}

async fn verify_scoped(
    multichain: &MultiChain,
    run_id: &str,
    source: &str,
    pr_number: Option<&str>,
) -> laravel::Result<VerificationCounts> {
    let streams = [
        "procurement.metadata",
        "procurement.status",
        "procurement.documents",
        "procurement.events",
        "procurement.corrections",
        "procurement.archive",
        "procurement.metadata.corrections",
        streams::FILE_METADATA,
    ];
    let mut index = BlockchainVerificationIndex::default();
    index.load_streams(multichain, &streams).await?;
    let mut counts = verify_procurements_indexed(&index, run_id, source, pr_number).await?;
    verify_latest_procurement_status(&index, run_id, source, pr_number, &mut counts).await?;

    let procurements = scoped_procurements(pr_number).await?;
    let procurement_numbers: HashMap<_, _> = procurements
        .iter()
        .map(|procurement| (procurement.id, procurement.pr_number.clone()))
        .collect();
    let scope_ids = procurements
        .iter()
        .map(|procurement| procurement.id)
        .collect::<Vec<_>>();

    let stages = match pr_number {
        Some(_) if scope_ids.is_empty() => Vec::new(),
        Some(_) => {
            ProcurementStage::query()
                .filter(ProcurementStage::procurement_id.is_in(&scope_ids))
                .get()
                .await?
        }
        None => ProcurementStage::query().get().await?,
    };
    let records = stages
        .iter()
        .map(|record| {
            mirror_record(
                record.id,
                procurement_numbers
                    .get(&record.procurement_id)
                    .map(String::as_str)
                    .unwrap_or("unknown"),
                record.txid.as_deref(),
                record.txid.as_deref(),
                Some(record.procurement_id),
                record,
            )
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    scan_stream(
        &index,
        StreamDefinition {
            run_id,
            source,
            pr_number,
            stream: "procurement.status",
            table: "procurement_stages",
            identity_field: "txid",
            skip_system: false,
        },
        records,
        &mut counts,
    )
    .await?;

    let documents = match pr_number {
        Some(_) if scope_ids.is_empty() => Vec::new(),
        Some(_) => {
            ProcurementDocument::query()
                .filter(ProcurementDocument::procurement_id.is_in(&scope_ids))
                .get()
                .await?
        }
        None => ProcurementDocument::query().get().await?,
    };
    let records = documents
        .iter()
        .map(|record| {
            mirror_record(
                record.id,
                procurement_numbers
                    .get(&record.procurement_id)
                    .map(String::as_str)
                    .unwrap_or("unknown"),
                record.txid.as_deref(),
                Some(&record.file_key),
                Some(record.procurement_id),
                record,
            )
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    scan_stream(
        &index,
        StreamDefinition {
            run_id,
            source,
            pr_number,
            stream: "procurement.documents",
            table: "procurement_documents",
            identity_field: "file_key",
            skip_system: false,
        },
        records,
        &mut counts,
    )
    .await?;

    let events = match pr_number {
        Some(_) if scope_ids.is_empty() => Vec::new(),
        Some(_) => {
            ProcurementEvent::query()
                .filter(ProcurementEvent::procurement_id.is_in(&scope_ids))
                .get()
                .await?
        }
        None => ProcurementEvent::query().get().await?,
    };
    let records = events
        .iter()
        .map(|record| {
            mirror_record(
                record.id,
                procurement_numbers
                    .get(&record.procurement_id)
                    .map(String::as_str)
                    .unwrap_or("unknown"),
                record.txid.as_deref(),
                record.txid.as_deref(),
                Some(record.procurement_id),
                record,
            )
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    scan_stream(
        &index,
        StreamDefinition {
            run_id,
            source,
            pr_number,
            stream: "procurement.events",
            table: "procurement_events",
            identity_field: "txid",
            skip_system: true,
        },
        records,
        &mut counts,
    )
    .await?;

    let corrections = match pr_number {
        Some(_) if scope_ids.is_empty() => Vec::new(),
        Some(_) => {
            ProcurementDocumentCorrection::query()
                .filter(ProcurementDocumentCorrection::procurement_id.is_in(&scope_ids))
                .get()
                .await?
        }
        None => ProcurementDocumentCorrection::query().get().await?,
    };
    let records = corrections
        .iter()
        .map(|record| {
            mirror_record(
                record.id,
                procurement_numbers
                    .get(&record.procurement_id)
                    .map(String::as_str)
                    .unwrap_or("unknown"),
                record.txid.as_deref(),
                record.txid.as_deref(),
                Some(record.procurement_id),
                record,
            )
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    scan_stream(
        &index,
        StreamDefinition {
            run_id,
            source,
            pr_number,
            stream: "procurement.corrections",
            table: "procurement_corrections",
            identity_field: "txid",
            skip_system: false,
        },
        records,
        &mut counts,
    )
    .await?;

    let archives = match pr_number {
        Some(_) if scope_ids.is_empty() => Vec::new(),
        Some(_) => {
            ProcurementArchive::query()
                .filter(ProcurementArchive::procurement_id.is_in(&scope_ids))
                .get()
                .await?
        }
        None => ProcurementArchive::query().get().await?,
    };
    let records = archives
        .iter()
        .map(|record| {
            mirror_record(
                record.id,
                procurement_numbers
                    .get(&record.procurement_id)
                    .map(String::as_str)
                    .unwrap_or("unknown"),
                record.txid.as_deref(),
                record.txid.as_deref(),
                Some(record.procurement_id),
                record,
            )
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    scan_stream(
        &index,
        StreamDefinition {
            run_id,
            source,
            pr_number,
            stream: "procurement.archive",
            table: "procurement_archives",
            identity_field: "txid",
            skip_system: false,
        },
        records,
        &mut counts,
    )
    .await?;

    let metadata_corrections = match pr_number {
        Some(_) if scope_ids.is_empty() => Vec::new(),
        Some(_) => {
            ProcurementMetadataCorrection::query()
                .filter(ProcurementMetadataCorrection::procurement_id.is_in(&scope_ids))
                .get()
                .await?
        }
        None => ProcurementMetadataCorrection::query().get().await?,
    };
    let records = metadata_corrections
        .iter()
        .map(|record| {
            mirror_record(
                record.id,
                procurement_numbers
                    .get(&record.procurement_id)
                    .map(String::as_str)
                    .unwrap_or("unknown"),
                record.txid.as_deref(),
                record.txid.as_deref(),
                Some(record.procurement_id),
                record,
            )
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    scan_stream(
        &index,
        StreamDefinition {
            run_id,
            source,
            pr_number,
            stream: "procurement.metadata.corrections",
            table: "procurement_metadata_corrections",
            identity_field: "txid",
            skip_system: false,
        },
        records,
        &mut counts,
    )
    .await?;

    let files = match pr_number {
        Some(pr) => {
            BlockchainFile::query()
                .filter(BlockchainFile::pr_number.eq(Some(pr.to_owned())))
                .get()
                .await?
        }
        None => BlockchainFile::query().get().await?,
    };
    let records = files
        .iter()
        .map(|record| {
            mirror_record(
                record.id,
                record.pr_number.as_deref().unwrap_or(&record.file_key),
                record.txid.as_deref(),
                Some(&record.file_key),
                None,
                record,
            )
        })
        .collect::<laravel::Result<Vec<_>>>()?;
    scan_stream(
        &index,
        StreamDefinition {
            run_id,
            source,
            pr_number,
            stream: streams::FILE_METADATA,
            table: "Files",
            identity_field: "file_key",
            skip_system: false,
        },
        records,
        &mut counts,
    )
    .await?;

    if counts.violations.is_empty() {
        resolve_stale_pending_violations(run_id, pr_number).await?;
    }

    Ok(counts)
}

async fn scoped_procurements(pr_number: Option<&str>) -> laravel::Result<Vec<Procurement>> {
    match pr_number {
        Some(pr_number) => {
            Procurement::query()
                .filter(Procurement::pr_number.eq(pr_number))
                .get()
                .await
        }
        None => Procurement::query().get().await,
    }
}

async fn resolve_stale_pending_violations(run_id: &str, pr_number: Option<&str>) -> laravel::Result<()> {
    let mut query = IntegrityViolationLog::query().filter(IntegrityViolationLog::recovery_status.eq("pending"));
    if let Some(pr_number) = pr_number {
        query = query.filter(IntegrityViolationLog::stream_key.eq(pr_number));
    }
    let mut pending = query.get().await?;

    for violation in &mut pending {
        update!(violation {
            recovery_status: "skipped",
            recovery_result: Some(json!({
                "reason": format!("Verification run {run_id} found no current integrity violations.")
            })),
        })
        .await?;
    }

    Ok(())
}

struct MirrorRecord {
    id: i64,
    stream_key: String,
    txid: Option<String>,
    identity: Option<String>,
    procurement_id: Option<i64>,
    snapshot: Value,
    stored_hash: Option<String>,
    record_hash: String,
}

fn mirror_record<T: Serialize + RecordHash>(
    id: i64,
    stream_key: &str,
    txid: Option<&str>,
    identity: Option<&str>,
    procurement_id: Option<i64>,
    record: &T,
) -> laravel::Result<MirrorRecord> {
    let snapshot = serde_json::to_value(record).map_err(|_| laravel::abort(500))?;
    let stored_hash = snapshot["data_hash"].as_str().map(str::to_owned);

    Ok(MirrorRecord {
        id,
        stream_key: stream_key.to_owned(),
        txid: txid.map(str::to_owned),
        identity: identity.map(str::to_owned),
        procurement_id,
        snapshot,
        stored_hash,
        record_hash: record.record_hash(),
    })
}

struct StreamDefinition<'a> {
    run_id: &'a str,
    source: &'a str,
    pr_number: Option<&'a str>,
    stream: &'a str,
    table: &'a str,
    identity_field: &'a str,
    skip_system: bool,
}

async fn scan_stream(
    index: &BlockchainVerificationIndex,
    definition: StreamDefinition<'_>,
    records: Vec<MirrorRecord>,
    counts: &mut VerificationCounts,
) -> laravel::Result<()> {
    let StreamDefinition {
        run_id,
        source,
        pr_number,
        stream,
        table,
        identity_field,
        skip_system,
    } = definition;
    let mut chain_by_identity = HashMap::new();
    for item in index.items(stream) {
        if let Some(identity) = chain_identity(item, identity_field) {
            chain_by_identity.insert(identity, item);
        }
    }

    let mut mirror_identities = HashSet::new();
    for record in records {
        counts.verified += 1;
        if let Some(identity) = &record.identity {
            mirror_identities.insert(identity.clone());
        }

        let chain_item = record
            .identity
            .as_deref()
            .and_then(|identity| chain_by_identity.get(identity).copied());
        let Some(chain_item) = chain_item else {
            record_violation(ViolationData {
                run_id,
                source,
                stream,
                stream_key: &record.stream_key,
                txid: record.txid.as_deref(),
                record_id: Some(record.id),
                kind: "unauthorized_record",
                mirror_snapshot: Some(&record.snapshot),
                chain_snapshot: None,
                field_differences: None,
            })
            .await?;
            count_violation(counts, "unauthorized_record");
            apply_record_verification(stream, &record.stream_key, record.txid.as_deref(), Some(record.id)).await?;
            continue;
        };

        let Some(chain) = item_json(chain_item) else {
            continue;
        };
        let chain_txid = chain_item["txid"].as_str().or(record.txid.as_deref());
        if identity_field != "txid" && !index.has_txid(stream, record.txid.as_deref()) {
            record_violation(ViolationData {
                run_id,
                source,
                stream,
                stream_key: &record.stream_key,
                txid: record.txid.as_deref(),
                record_id: Some(record.id),
                kind: "unauthorized_record",
                mirror_snapshot: Some(&record.snapshot),
                chain_snapshot: None,
                field_differences: None,
            })
            .await?;
            count_violation(counts, "unauthorized_record");
        }

        let projected = project_payload(table, &chain, record.procurement_id);
        let differences = compare_records(&record.snapshot, &projected);
        let stored_hash = record.stored_hash.clone().filter(|value| !value.is_empty());
        if let Some(stored_hash) = stored_hash
            && stored_hash != record.record_hash
        {
            if differences.is_empty() {
                refresh_record_hash(table, record.id, &record.record_hash).await?;
                resolve_pending_hash_mismatches(stream, &record.stream_key, record.txid.as_deref(), Some(record.id))
                    .await?;
            } else {
                let hash_differences = Value::Array(differences.clone());
                record_violation(ViolationData {
                    run_id,
                    source,
                    stream,
                    stream_key: &record.stream_key,
                    txid: chain_txid,
                    record_id: Some(record.id),
                    kind: "hash_mismatch",
                    mirror_snapshot: Some(&record.snapshot),
                    chain_snapshot: Some(&chain),
                    field_differences: Some(&hash_differences),
                })
                .await?;
                count_violation(counts, "hash_mismatch");
                apply_record_verification(stream, &record.stream_key, record.txid.as_deref(), Some(record.id)).await?;
                continue;
            }
        }
        let (address_differences, differences) = split_user_address(differences);

        if address_differences.is_empty() && differences.is_empty() {
            resolve_pending_content_mismatches(stream, &record.stream_key, record.txid.as_deref(), Some(record.id))
                .await?;
        }

        if !address_differences.is_empty() {
            let address_differences = Value::Array(address_differences);
            record_violation(ViolationData {
                run_id,
                source,
                stream,
                stream_key: &record.stream_key,
                txid: chain_txid,
                record_id: Some(record.id),
                kind: "user_address_tampered",
                mirror_snapshot: Some(&record.snapshot),
                chain_snapshot: Some(&chain),
                field_differences: Some(&address_differences),
            })
            .await?;
            count_violation(counts, "user_address_tampered");
        }
        if !differences.is_empty() {
            let differences = Value::Array(differences);
            record_violation(ViolationData {
                run_id,
                source,
                stream,
                stream_key: &record.stream_key,
                txid: chain_txid,
                record_id: Some(record.id),
                kind: "content_mismatch",
                mirror_snapshot: Some(&record.snapshot),
                chain_snapshot: Some(&chain),
                field_differences: Some(&differences),
            })
            .await?;
            count_violation(counts, "content_mismatch");
        }

        apply_record_verification(stream, &record.stream_key, record.txid.as_deref(), Some(record.id)).await?;
    }

    for item in index.items(stream) {
        let Some(identity) = chain_identity(item, identity_field) else {
            continue;
        };
        if mirror_identities.contains(&identity) {
            continue;
        }
        let Some(chain) = item_json(item) else {
            continue;
        };
        let stream_key = stream_key(item).unwrap_or_else(|| "unknown".to_owned());
        if let Some(pr_number) = pr_number
            && stream_key != pr_number
        {
            continue;
        }
        if skip_system && stream_key == "system" {
            continue;
        }

        record_violation(ViolationData {
            run_id,
            source,
            stream,
            stream_key: &stream_key,
            txid: item["txid"].as_str(),
            record_id: None,
            kind: "row_deleted",
            mirror_snapshot: None,
            chain_snapshot: Some(&chain),
            field_differences: None,
        })
        .await?;
        count_violation(counts, "row_deleted");
    }

    Ok(())
}

fn chain_identity(item: &Value, identity_field: &str) -> Option<String> {
    if identity_field == "txid" {
        return item["txid"]
            .as_str()
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
    }

    item_json(item)?[identity_field]
        .as_str()
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn count_violation(counts: &mut VerificationCounts, kind: &str) {
    *counts.violations.entry(kind.to_owned()).or_default() += 1;
}

async fn resolve_pending_content_mismatches(
    stream: &str,
    stream_key: &str,
    txid: Option<&str>,
    record_id: Option<i64>,
) -> laravel::Result<()> {
    resolve_pending_violations(
        stream,
        stream_key,
        txid,
        record_id,
        "content_mismatch",
        "Verifier re-ran with blockchain payload projection and found no remaining DB/blockchain mismatch. Marked non-actionable; original audit record retained.",
    )
    .await
}

async fn resolve_pending_hash_mismatches(
    stream: &str,
    stream_key: &str,
    txid: Option<&str>,
    record_id: Option<i64>,
) -> laravel::Result<()> {
    resolve_pending_violations(
        stream,
        stream_key,
        txid,
        record_id,
        "hash_mismatch",
        "Verifier re-ran with canonical blockchain comparison and found the DB record content matches trusted chain data. Local stale hash was refreshed; original audit record retained.",
    )
    .await
}

async fn resolve_pending_violations(
    stream: &str,
    stream_key: &str,
    txid: Option<&str>,
    record_id: Option<i64>,
    violation_type: &str,
    reason: &str,
) -> laravel::Result<()> {
    let Some(query) = pending_violation_query(stream, stream_key, txid, record_id) else {
        return Ok(());
    };
    let mut violations = query
        .filter(IntegrityViolationLog::violation_type.eq(violation_type))
        .get()
        .await?;

    for violation in &mut violations {
        update!(violation {
            recovery_status: "skipped",
            recovery_result: Some(json!({ "reason": reason })),
        })
        .await?;
    }

    Ok(())
}

async fn has_pending_violation(
    stream: &str,
    stream_key: &str,
    txid: Option<&str>,
    record_id: Option<i64>,
) -> laravel::Result<bool> {
    let Some(query) = pending_violation_query(stream, stream_key, txid, record_id) else {
        return Ok(false);
    };

    query.exists().await
}

fn stored_violation_streams(stream: &str) -> Vec<&str> {
    if stream == streams::FILE_METADATA {
        vec![stream, streams::LEGACY_FILE_METADATA]
    } else {
        vec![stream]
    }
}

fn pending_violation_query(
    stream: &str,
    stream_key: &str,
    txid: Option<&str>,
    record_id: Option<i64>,
) -> Option<laravel::db::Builder<IntegrityViolationLog>> {
    let mut query = IntegrityViolationLog::query()
        .filter(IntegrityViolationLog::recovery_status.eq("pending"))
        .filter(IntegrityViolationLog::stream.is_in(stored_violation_streams(stream)))
        .filter(IntegrityViolationLog::stream_key.eq(stream_key));

    if let Some(txid) = txid.filter(|value| !value.is_empty()) {
        query = query.filter(IntegrityViolationLog::txid.eq(Some(txid.to_owned())));
    } else {
        let record_id = record_id?;
        query = query.filter(IntegrityViolationLog::record_id.eq(Some(record_id)));
    }

    Some(query)
}

async fn refresh_record_hash(table: &str, record_id: i64, hash: &str) -> laravel::Result<()> {
    match table {
        "procurements" => {
            if let Some(mut record) = Procurement::find(record_id).await? {
                update!(record {
                    data_hash: Some(hash.to_owned()),
                    blockchain_hash: Some(hash.to_owned()),
                })
                .await?;
            }
        }
        "procurement_stages" => {
            if let Some(mut record) = ProcurementStage::find(record_id).await? {
                update!(record {
                    data_hash: Some(hash.to_owned()),
                    blockchain_hash: Some(hash.to_owned()),
                })
                .await?;
            }
        }
        "procurement_documents" => {
            if let Some(mut record) = ProcurementDocument::find(record_id).await? {
                update!(record {
                    data_hash: Some(hash.to_owned()),
                    blockchain_hash: Some(hash.to_owned()),
                })
                .await?;
            }
        }
        "procurement_events" => {
            if let Some(mut record) = ProcurementEvent::find(record_id).await? {
                update!(record {
                    data_hash: Some(hash.to_owned()),
                    blockchain_hash: Some(hash.to_owned()),
                })
                .await?;
            }
        }
        "procurement_corrections" => {
            if let Some(mut record) = ProcurementDocumentCorrection::find(record_id).await? {
                update!(record {
                    data_hash: Some(hash.to_owned()),
                    blockchain_hash: Some(hash.to_owned()),
                })
                .await?;
            }
        }
        "procurement_archives" => {
            if let Some(mut record) = ProcurementArchive::find(record_id).await? {
                update!(record {
                    data_hash: Some(hash.to_owned()),
                    blockchain_hash: Some(hash.to_owned()),
                })
                .await?;
            }
        }
        "procurement_metadata_corrections" => {
            if let Some(mut record) = ProcurementMetadataCorrection::find(record_id).await? {
                update!(record {
                    data_hash: Some(hash.to_owned()),
                    blockchain_hash: Some(hash.to_owned()),
                })
                .await?;
            }
        }
        "Files" => {
            if let Some(mut record) = BlockchainFile::find(record_id).await? {
                update!(record {
                    data_hash: Some(hash.to_owned()),
                    blockchain_hash: Some(hash.to_owned()),
                })
                .await?;
            }
        }
        _ => {}
    }

    Ok(())
}

async fn apply_record_verification(
    stream: &str,
    stream_key: &str,
    txid: Option<&str>,
    record_id: Option<i64>,
) -> laravel::Result<()> {
    let has_breach = if stream == "procurement.metadata" {
        IntegrityViolationLog::query()
            .filter(IntegrityViolationLog::recovery_status.eq("pending"))
            .filter(IntegrityViolationLog::stream.eq(stream))
            .filter(IntegrityViolationLog::stream_key.eq(stream_key))
            .exists()
            .await?
    } else {
        has_pending_violation(stream, stream_key, txid, record_id).await?
    };

    match stream {
        "procurement.metadata" => {
            if let Some(record_id) = record_id
                && let Some(mut record) = Procurement::find(record_id).await?
            {
                update!(record {
                    has_breach,
                    is_blockchain_verified: true,
                    last_verified_at: Some(laravel::now()),
                })
                .await?;
            }
        }
        "procurement.status" => {
            if let Some(record_id) = record_id
                && let Some(mut record) = ProcurementStage::find(record_id).await?
            {
                update!(record {
                    has_breach,
                    is_blockchain_verified: true,
                    last_verified_at: Some(laravel::now()),
                })
                .await?;
            }
        }
        "procurement.documents" => {
            if let Some(record_id) = record_id
                && let Some(mut record) = ProcurementDocument::find(record_id).await?
            {
                update!(record {
                    has_breach,
                    is_blockchain_verified: true,
                    last_verified_at: Some(laravel::now()),
                })
                .await?;
            }
        }
        "procurement.events" => {
            if let Some(record_id) = record_id
                && let Some(mut record) = ProcurementEvent::find(record_id).await?
            {
                update!(record {
                    has_breach,
                    is_blockchain_verified: true,
                    last_verified_at: Some(laravel::now()),
                })
                .await?;
            }
        }
        "procurement.corrections" => {
            if let Some(record_id) = record_id
                && let Some(mut record) = ProcurementDocumentCorrection::find(record_id).await?
            {
                update!(record {
                    has_breach,
                    is_blockchain_verified: true,
                    last_verified_at: Some(laravel::now()),
                })
                .await?;
            }
        }
        "procurement.archive" => {
            if let Some(record_id) = record_id
                && let Some(mut record) = ProcurementArchive::find(record_id).await?
            {
                update!(record {
                    has_breach,
                    is_blockchain_verified: true,
                    last_verified_at: Some(laravel::now()),
                })
                .await?;
            }
        }
        "procurement.metadata.corrections" => {
            if let Some(record_id) = record_id
                && let Some(mut record) = ProcurementMetadataCorrection::find(record_id).await?
            {
                update!(record {
                    has_breach,
                    is_blockchain_verified: true,
                    last_verified_at: Some(laravel::now()),
                })
                .await?;
            }
        }
        streams::FILE_METADATA => {
            if let Some(record_id) = record_id
                && let Some(mut record) = BlockchainFile::find(record_id).await?
            {
                update!(record {
                    has_breach,
                    is_blockchain_verified: true,
                    last_verified_at: Some(laravel::now()),
                })
                .await?;
            }
        }
        _ => {}
    }

    Ok(())
}

struct ViolationData<'a> {
    run_id: &'a str,
    source: &'a str,
    stream: &'a str,
    stream_key: &'a str,
    txid: Option<&'a str>,
    record_id: Option<i64>,
    kind: &'a str,
    mirror_snapshot: Option<&'a Value>,
    chain_snapshot: Option<&'a Value>,
    field_differences: Option<&'a Value>,
}

async fn record_violation(data: ViolationData<'_>) -> laravel::Result<()> {
    let ViolationData {
        run_id,
        source,
        stream,
        stream_key,
        txid,
        record_id,
        kind,
        mirror_snapshot,
        chain_snapshot,
        field_differences,
    } = data;
    let pending = IntegrityViolationLog::query()
        .filter(
            IntegrityViolationLog::stream.is_in(stored_violation_streams(stream))
                & IntegrityViolationLog::stream_key.eq(stream_key)
                & IntegrityViolationLog::violation_type.eq(kind)
                & IntegrityViolationLog::recovery_status.eq("pending"),
        )
        .get()
        .await?;

    for mut violation in pending {
        let same_record = if let Some(txid) = txid {
            violation.txid.as_deref() == Some(txid)
        } else {
            violation.record_id == record_id
        };
        if same_record {
            update!(violation {
                recovery_status: "superseded",
                recovery_result: Some(json!({ "reason": format!("Superseded by verification run {run_id}.") })),
            })
            .await?;
        }
    }

    let violation = create!(IntegrityViolationLog {
        stream,
        stream_key,
        txid,
        record_id,
        violation_type: kind,
        severity: severity(kind),
        field_differences: field_differences.cloned(),
        mirror_snapshot: mirror_snapshot.cloned(),
        chain_snapshot: chain_snapshot.cloned(),
        recovery_status: "pending",
        verification_run_id: Some(run_id.to_owned()),
        source,
        ..
    })
    .await?;

    if let Err(error) = integrity_notifications::notify_breach(&violation).await {
        tracing::error!(
            violation_id = violation.id,
            %error,
            "Failed to dispatch integrity breach notifications"
        );
    }

    Ok(())
}

fn severity(kind: &str) -> &'static str {
    match kind {
        "hash_mismatch" | "content_mismatch" | "unauthorized_record" => "critical",
        "user_address_tampered" => "high",
        "unauthorized_publisher" => "medium",
        "row_deleted" => "low",
        _ => "medium",
    }
}

#[derive(Default)]
pub struct BlockchainVerificationIndex {
    streams: HashMap<String, IndexedStream>,
}

#[derive(Default)]
struct IndexedStream {
    items: Vec<Value>,
    by_txid: HashMap<String, usize>,
    by_pr_number: BTreeMap<String, Vec<usize>>,
}

impl BlockchainVerificationIndex {
    pub async fn load_streams(&mut self, multichain: &MultiChain, streams: &[&str]) -> laravel::Result<()> {
        for stream in streams {
            self.load_stream(multichain, stream).await?;
        }

        Ok(())
    }

    pub async fn load_stream(&mut self, multichain: &MultiChain, stream: &str) -> laravel::Result<()> {
        if self.streams.contains_key(stream) {
            return Ok(());
        }

        let items = multichain.list_stream_items(stream, true, ITEM_LIMIT, 0).await?;
        let mut indexed = IndexedStream {
            items,
            ..IndexedStream::default()
        };

        for (index, item) in indexed.items.iter().enumerate() {
            if let Some(txid) = item["txid"].as_str().filter(|value| !value.is_empty()) {
                indexed.by_txid.insert(txid.to_owned(), index);
            }

            if let Some(key) = stream_key(item) {
                indexed.by_pr_number.entry(key).or_default().push(index);
            }
        }

        self.streams.insert(stream.to_owned(), indexed);
        Ok(())
    }

    pub fn reset(&mut self) {
        self.streams.clear();
    }

    pub fn is_loaded(&self, stream: &str) -> bool {
        self.streams.contains_key(stream)
    }

    pub fn items(&self, stream: &str) -> &[Value] {
        self.streams
            .get(stream)
            .map(|indexed| indexed.items.as_slice())
            .unwrap_or_default()
    }

    pub fn item_by_txid(&self, stream: &str, txid: Option<&str>) -> Option<&Value> {
        let txid = txid?;
        let indexed = self.streams.get(stream)?;
        let position = indexed.by_txid.get(txid)?;
        indexed.items.get(*position)
    }

    pub fn json_by_txid(&self, stream: &str, txid: Option<&str>) -> Option<Value> {
        let item = self.item_by_txid(stream, txid)?;
        item_json(item)
    }

    pub fn items_by_pr_number(&self, stream: &str, pr_number: &str) -> Vec<&Value> {
        let Some(indexed) = self.streams.get(stream) else {
            return Vec::new();
        };

        indexed
            .by_pr_number
            .get(pr_number)
            .into_iter()
            .flatten()
            .filter_map(|position| indexed.items.get(*position))
            .collect()
    }

    pub fn latest_json_by_pr_number(&self, stream: &str, pr_number: &str) -> Option<Value> {
        let items = self.items_by_pr_number(stream, pr_number);
        item_json(items.last()?)
    }

    pub fn txids(&self, stream: &str) -> Vec<&str> {
        let Some(indexed) = self.streams.get(stream) else {
            return Vec::new();
        };

        indexed.by_txid.keys().map(String::as_str).collect()
    }

    pub fn pr_numbers(&self, stream: &str) -> Vec<&str> {
        self.streams
            .get(stream)
            .map(|indexed| indexed.by_pr_number.keys().map(String::as_str).collect())
            .unwrap_or_default()
    }

    pub fn has_txid(&self, stream: &str, txid: Option<&str>) -> bool {
        self.item_by_txid(stream, txid).is_some()
    }

    pub fn has_field_value(&self, stream: &str, field: &str, value: &str) -> bool {
        self.items(stream)
            .iter()
            .any(|item| item_json(item).is_some_and(|data| data[field].as_str() == Some(value)))
    }
}

fn stream_key(item: &Value) -> Option<String> {
    let data = item_json(item);
    if let Some(data) = data.as_ref() {
        for field in ["pr_number", "file_key", "stream_key"] {
            if let Some(value) = data[field].as_str().filter(|value| !value.is_empty()) {
                return Some(value.to_owned());
            }
        }
    }

    item["keys"]
        .as_array()?
        .first()?
        .as_str()
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn item_json(item: &Value) -> Option<Value> {
    let data = item.pointer("/data/json").or_else(|| item.get("data"))?;
    match data {
        Value::Object(_) => Some(data.clone()),
        Value::String(value) => serde_json::from_str(value).ok(),
        _ => None,
    }
}

/// The revision history of a stream key, oldest first, as shown by the revision tree.
pub async fn revision_history(
    multichain: &MultiChain,
    stream: &str,
    key: &str,
    current_txid: Option<&str>,
) -> laravel::Result<Vec<Value>> {
    let mut items = multichain
        .list_stream_key_items_from(stream, key, true, 100, 0, false)
        .await?;
    items.sort_by_key(|item| item["blocktime"].as_i64().unwrap_or_default());

    let total = items.len();
    let mut revisions = Vec::with_capacity(total);
    let mut parent_txid: Option<String> = None;

    for (index, item) in items.iter().enumerate() {
        let Some(txid) = item["txid"].as_str().filter(|value| !value.is_empty()) else {
            continue;
        };
        let data = item_json(item).unwrap_or_else(|| json!({}));
        let blocktime = item["blocktime"]
            .as_i64()
            .and_then(|seconds| laravel::time::Timestamp::from_second(seconds).ok())
            .map(|time| time.format("%Y-%m-%dT%H:%M:%SZ").to_string());
        let publisher = item["publisher"]
            .as_str()
            .or_else(|| item["publish_address"].as_str())
            .map(str::to_owned);
        let data_hash = data["data_hash"]
            .as_str()
            .or_else(|| data["hash"].as_str())
            .or_else(|| data["record_hash"].as_str())
            .unwrap_or_default()
            .to_owned();

        revisions.push(json!({
            "txid": txid,
            "revision_number": index + 1,
            "parent_txid": parent_txid,
            "is_latest_revision": index + 1 == total,
            "is_current": current_txid == Some(txid),
            "blocktime": blocktime,
            "publisher_address": publisher,
            "data_hash": data_hash,
            "breach_detected_at": Value::Null,
            "breach_type": Value::Null,
            "repaired_at": Value::Null,
        }));
        parent_txid = Some(txid.to_owned());
    }

    Ok(revisions)
}
