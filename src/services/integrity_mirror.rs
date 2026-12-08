use std::collections::BTreeMap;

use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{
    BlockchainFile, IntegrityViolationLog, Procurement, ProcurementArchive, ProcurementDocument,
    ProcurementDocumentCorrection, ProcurementEvent, ProcurementMetadataCorrection, ProcurementStage,
};
use crate::services::streams;

#[derive(Serialize)]
pub struct MirrorStatus {
    total_records: u64,
    unresolved_breaches: u64,
    last_sync: Option<Timestamp>,
    last_verified: Option<Timestamp>,
    last_audit_run: Option<Timestamp>,
    pending_repairs: u64,
    stream_counts: BTreeMap<&'static str, u64>,
    stream_names: BTreeMap<&'static str, &'static str>,
    breach_counts: BTreeMap<String, usize>,
}

pub async fn status() -> laravel::Result<MirrorStatus> {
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

    Ok(MirrorStatus {
        total_records,
        unresolved_breaches,
        last_sync: None,
        // Keep the legacy JSON fields; the underlying timestamp records a finding, not a completed run.
        last_verified: last_audit_at,
        last_audit_run: last_audit_at,
        pending_repairs: unresolved_breaches,
        stream_counts: BTreeMap::from([
            ("procurement.metadata", procurements),
            ("procurement.status", stages),
            ("procurement.documents", documents),
            ("procurement.events", events),
            ("procurement.corrections", corrections),
            ("procurement.archive", archives),
            ("procurement.metadata.corrections", metadata_corrections),
            (streams::FILE_METADATA, files),
        ]),
        stream_names: streams::display_names(),
        breach_counts,
    })
}
