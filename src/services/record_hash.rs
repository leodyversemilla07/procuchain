use laravel::model::update;
use laravel::time::{Dates, Timestamp, civil::Date};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::models::{
    BlockchainFile, Procurement, ProcurementArchive, ProcurementDocument, ProcurementDocumentCorrection,
    ProcurementEvent, ProcurementMetadataCorrection, ProcurementStage,
};

pub trait RecordHash {
    fn record_hash(&self) -> String;
}

pub fn file_data_hash(
    file_key: &str,
    filename: &str,
    mime_type: &str,
    size: i64,
    hash: &str,
    storage_method: &str,
) -> String {
    payload_hash(&BlockchainFileHash {
        file_key,
        filename,
        mime_type,
        size,
        hash,
        storage_method,
    })
}

pub async fn refresh_all() -> laravel::Result<()> {
    refresh_procurements().await?;
    refresh_stages().await?;
    refresh_documents().await?;
    refresh_events().await?;
    refresh_document_corrections().await?;
    refresh_archives().await?;
    refresh_metadata_corrections().await?;
    refresh_files().await
}

async fn refresh_procurements() -> laravel::Result<()> {
    let mut records = Procurement::query().get().await?;
    for record in &mut records {
        let hash = record.record_hash();
        if record.data_hash.as_deref() != Some(hash.as_str()) {
            update!(record {
                data_hash: Some(hash.clone()),
                blockchain_hash: Some(hash),
            })
            .await?;
        }
    }

    Ok(())
}

async fn refresh_stages() -> laravel::Result<()> {
    let mut records = ProcurementStage::query().get().await?;
    for record in &mut records {
        let hash = record.record_hash();
        if record.data_hash.as_deref() != Some(hash.as_str()) {
            update!(record {
                data_hash: Some(hash.clone()),
                blockchain_hash: Some(hash),
            })
            .await?;
        }
    }

    Ok(())
}

async fn refresh_documents() -> laravel::Result<()> {
    let mut records = ProcurementDocument::query().get().await?;
    for record in &mut records {
        let hash = record.record_hash();
        if record.data_hash.as_deref() != Some(hash.as_str()) {
            update!(record {
                data_hash: Some(hash.clone()),
                blockchain_hash: Some(hash),
            })
            .await?;
        }
    }

    Ok(())
}

async fn refresh_events() -> laravel::Result<()> {
    let mut records = ProcurementEvent::query().get().await?;
    for record in &mut records {
        let hash = record.record_hash();
        if record.data_hash.as_deref() != Some(hash.as_str()) {
            update!(record {
                data_hash: Some(hash.clone()),
                blockchain_hash: Some(hash),
            })
            .await?;
        }
    }

    Ok(())
}

async fn refresh_document_corrections() -> laravel::Result<()> {
    let mut records = ProcurementDocumentCorrection::query().get().await?;
    for record in &mut records {
        let hash = record.record_hash();
        if record.data_hash.as_deref() != Some(hash.as_str()) {
            update!(record {
                data_hash: Some(hash.clone()),
                blockchain_hash: Some(hash),
            })
            .await?;
        }
    }

    Ok(())
}

async fn refresh_archives() -> laravel::Result<()> {
    let mut records = ProcurementArchive::query().get().await?;
    for record in &mut records {
        let hash = record.record_hash();
        if record.data_hash.as_deref() != Some(hash.as_str()) {
            update!(record {
                data_hash: Some(hash.clone()),
                blockchain_hash: Some(hash),
            })
            .await?;
        }
    }

    Ok(())
}

async fn refresh_metadata_corrections() -> laravel::Result<()> {
    let mut records = ProcurementMetadataCorrection::query().get().await?;
    for record in &mut records {
        let hash = record.record_hash();
        if record.data_hash.as_deref() != Some(hash.as_str()) {
            update!(record {
                data_hash: Some(hash.clone()),
                blockchain_hash: Some(hash),
            })
            .await?;
        }
    }

    Ok(())
}

async fn refresh_files() -> laravel::Result<()> {
    let mut records = BlockchainFile::query().get().await?;
    for record in &mut records {
        let hash = record.record_hash();
        if record.data_hash.as_deref() != Some(hash.as_str()) {
            update!(record {
                data_hash: Some(hash.clone()),
                blockchain_hash: Some(hash),
            })
            .await?;
        }
    }

    Ok(())
}

fn payload_hash<T: Serialize>(payload: &T) -> String {
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(payload).expect("record hash payload is serializable"))
    )
}

fn timestamp_value(value: &Timestamp) -> String {
    value.format("%Y-%m-%d %H:%M:%S")
}

fn optional_timestamp(value: &Option<Timestamp>) -> Option<String> {
    value.as_ref().map(timestamp_value)
}

fn optional_date(value: &Option<Date>) -> Option<String> {
    value.as_ref().map(|value| value.format("%Y-%m-%d %H:%M:%S"))
}

#[derive(Serialize)]
struct ProcurementHash<'a> {
    pr_number: &'a str,
    app_reference: Option<&'a str>,
    title: &'a str,
    description: Option<&'a str>,
    category: &'a str,
    procurement_mode: &'a str,
    office: Option<&'a str>,
    end_user: Option<&'a str>,
    fund_source: Option<&'a str>,
    prepared_by: Option<&'a str>,
    abc_amount: f64,
    delivery_location: Option<&'a str>,
    delivery_date: Option<String>,
    delivery_term_days: Option<i32>,
    philgeps_reference: Option<&'a str>,
    philgeps_posting_date: Option<String>,
    bac_resolution_number: Option<&'a str>,
    bac_resolution_date: Option<String>,
    approved_by: Option<&'a str>,
    approval_date: Option<String>,
    user_address: Option<&'a str>,
    user_id: Option<&'a str>,
    initiated_at: Option<String>,
}

impl RecordHash for Procurement {
    fn record_hash(&self) -> String {
        payload_hash(&ProcurementHash {
            pr_number: &self.pr_number,
            app_reference: self.app_reference.as_deref(),
            title: &self.title,
            description: self.description.as_deref(),
            category: &self.category,
            procurement_mode: &self.procurement_mode,
            office: self.office.as_deref(),
            end_user: self.end_user.as_deref(),
            fund_source: self.fund_source.as_deref(),
            prepared_by: self.prepared_by.as_deref(),
            abc_amount: self.abc_amount.to_f64().unwrap_or_default(),
            delivery_location: self.delivery_location.as_deref(),
            delivery_date: optional_date(&self.delivery_date),
            delivery_term_days: self.delivery_term_days,
            philgeps_reference: self.philgeps_reference.as_deref(),
            philgeps_posting_date: optional_date(&self.philgeps_posting_date),
            bac_resolution_number: self.bac_resolution_number.as_deref(),
            bac_resolution_date: optional_date(&self.bac_resolution_date),
            approved_by: self.approved_by.as_deref(),
            approval_date: optional_date(&self.approval_date),
            user_address: self.user_address.as_deref(),
            user_id: self.user_id.as_deref(),
            initiated_at: optional_timestamp(&self.initiated_at),
        })
    }
}

#[derive(Serialize)]
struct ProcurementStageHash<'a> {
    procurement_id: i64,
    stage: &'a str,
    status: &'a str,
    previous_status: Option<&'a str>,
    entered_at: String,
    user_address: Option<&'a str>,
}

impl RecordHash for ProcurementStage {
    fn record_hash(&self) -> String {
        payload_hash(&ProcurementStageHash {
            procurement_id: self.procurement_id,
            stage: &self.stage,
            status: &self.status,
            previous_status: self.previous_status.as_deref(),
            entered_at: timestamp_value(&self.entered_at),
            user_address: self.user_address.as_deref(),
        })
    }
}

#[derive(Serialize)]
struct ProcurementDocumentHash<'a> {
    procurement_id: i64,
    document_type: &'a str,
    filename: &'a str,
    file_key: &'a str,
    hash: &'a str,
    uploaded_by: &'a str,
    uploaded_at: String,
}

impl RecordHash for ProcurementDocument {
    fn record_hash(&self) -> String {
        payload_hash(&ProcurementDocumentHash {
            procurement_id: self.procurement_id,
            document_type: &self.document_type,
            filename: &self.filename,
            file_key: &self.file_key,
            hash: &self.hash,
            uploaded_by: &self.uploaded_by,
            uploaded_at: timestamp_value(&self.uploaded_at),
        })
    }
}

#[derive(Serialize)]
struct ProcurementEventHash<'a> {
    procurement_id: i64,
    event_type: &'a str,
    category: &'a str,
    severity: &'a str,
    details: &'a str,
    stage: &'a str,
    occurred_at: String,
}

impl RecordHash for ProcurementEvent {
    fn record_hash(&self) -> String {
        payload_hash(&ProcurementEventHash {
            procurement_id: self.procurement_id,
            event_type: &self.event_type,
            category: &self.category,
            severity: &self.severity,
            details: &self.details,
            stage: &self.stage,
            occurred_at: timestamp_value(&self.occurred_at),
        })
    }
}

#[derive(Serialize)]
struct ProcurementDocumentCorrectionHash<'a> {
    procurement_id: i64,
    correction_type: &'a str,
    action: &'a str,
    reason: &'a str,
    original_txid: &'a str,
    corrected_by: &'a str,
    corrected_at: String,
}

impl RecordHash for ProcurementDocumentCorrection {
    fn record_hash(&self) -> String {
        payload_hash(&ProcurementDocumentCorrectionHash {
            procurement_id: self.procurement_id,
            correction_type: &self.correction_type,
            action: &self.action,
            reason: &self.reason,
            original_txid: &self.original_txid,
            corrected_by: &self.corrected_by,
            corrected_at: timestamp_value(&self.corrected_at),
        })
    }
}

#[derive(Serialize)]
struct ProcurementArchiveHash<'a> {
    procurement_id: i64,
    action: &'a str,
    reason: Option<&'a str>,
    user_id: Option<i64>,
    archived_at: String,
}

impl RecordHash for ProcurementArchive {
    fn record_hash(&self) -> String {
        payload_hash(&ProcurementArchiveHash {
            procurement_id: self.procurement_id,
            action: &self.action,
            reason: self.reason.as_deref(),
            user_id: self.user_id,
            archived_at: timestamp_value(&self.archived_at),
        })
    }
}

#[derive(Serialize)]
struct ProcurementMetadataCorrectionHash<'a> {
    procurement_id: i64,
    correction_type: &'a str,
    reason: &'a str,
    corrected_by: &'a str,
    corrected_at: String,
}

impl RecordHash for ProcurementMetadataCorrection {
    fn record_hash(&self) -> String {
        payload_hash(&ProcurementMetadataCorrectionHash {
            procurement_id: self.procurement_id,
            correction_type: &self.correction_type,
            reason: &self.reason,
            corrected_by: &self.corrected_by,
            corrected_at: timestamp_value(&self.corrected_at),
        })
    }
}

#[derive(Serialize)]
struct BlockchainFileHash<'a> {
    file_key: &'a str,
    filename: &'a str,
    mime_type: &'a str,
    size: i64,
    hash: &'a str,
    storage_method: &'a str,
}

impl RecordHash for BlockchainFile {
    fn record_hash(&self) -> String {
        file_data_hash(
            &self.file_key,
            &self.filename,
            &self.mime_type,
            self.size,
            &self.hash,
            &self.storage_method,
        )
    }
}
