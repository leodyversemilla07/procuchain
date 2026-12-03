use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};
use serde::Serialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::models::{
    BlockchainFile, Procurement, ProcurementArchive, ProcurementDocument, ProcurementDocumentCorrection,
    ProcurementEvent, ProcurementMetadataCorrection, ProcurementStage,
};
use crate::services::multichain::MultiChain;

const ITEM_LIMIT: u64 = 10_000;

#[derive(Debug, Serialize)]
pub struct SyncCounts {
    procurements: usize,
    stages: usize,
    documents: usize,
    events: usize,
    corrections: usize,
    archives: usize,
    metadata_corrections: usize,
    #[serde(rename = "Files")]
    files: usize,
}

pub async fn sync_all(multichain: &MultiChain) -> laravel::Result<SyncCounts> {
    sync(multichain, None).await
}

pub async fn sync_pr(multichain: &MultiChain, pr_number: &str) -> laravel::Result<SyncCounts> {
    sync(multichain, Some(pr_number)).await
}

async fn sync(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<SyncCounts> {
    let procurements = sync_metadata(multichain, pr_number).await?;
    let stages = sync_stages(multichain, pr_number).await?;
    let documents = sync_documents(multichain, pr_number).await?;
    let events = sync_events(multichain, pr_number).await?;
    let corrections = sync_document_corrections(multichain, pr_number).await?;
    let archives = sync_archives(multichain, pr_number).await?;
    let metadata_corrections = sync_metadata_corrections(multichain, pr_number).await?;
    let files = sync_files(multichain, pr_number).await?;

    Ok(SyncCounts {
        procurements,
        stages,
        documents,
        events,
        corrections,
        archives,
        metadata_corrections,
        files,
    })
}

async fn sync_metadata(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<usize> {
    let mut count = 0;
    for item in stream_items(multichain, "procurement.metadata").await? {
        let Some(data) = item_data(&item) else { continue };
        if !matches_pr(&item, &data, pr_number) {
            continue;
        }
        let Some(pr_number) = text(&data, "pr_number") else {
            continue;
        };
        let title = text(&data, "title").unwrap_or_else(|| pr_number.clone());
        let abc_amount = decimal(&data, "abc_amount");
        let metadata_txid = text(&item, "txid");
        let attributes = ProcurementAttributes::from_metadata(&data, &title, abc_amount);

        let mut procurement = Procurement::query()
            .filter(Procurement::pr_number.eq(&pr_number))
            .first()
            .await?;
        if let Some(procurement) = &mut procurement {
            update!(procurement {
                app_reference: attributes.app_reference,
                title: attributes.title,
                description: attributes.description,
                other_description: attributes.other_description,
                category: attributes.category,
                procurement_mode: attributes.procurement_mode,
                negotiated_procurement_type: attributes.negotiated_procurement_type,
                office: attributes.office,
                end_user: attributes.end_user,
                fund_source: attributes.fund_source,
                prepared_by: attributes.prepared_by,
                abc_amount: attributes.abc_amount,
                delivery_location: attributes.delivery_location,
                delivery_date: attributes.delivery_date,
                delivery_term_days: attributes.delivery_term_days,
                bac_resolution_number: attributes.bac_resolution_number,
                bac_resolution_date: attributes.bac_resolution_date,
                philgeps_reference: attributes.philgeps_reference,
                philgeps_posting_date: attributes.philgeps_posting_date,
                approved_by: attributes.approved_by,
                approval_date: attributes.approval_date,
                user_id: attributes.user_id,
                user_address: attributes.user_address,
                current_status: attributes.current_status,
                initiated_at: attributes.initiated_at,
                metadata_txid: metadata_txid.clone(),
                blockchain_write_status: "done",
                blockchain_write_error: None::<String>,
                is_blockchain_verified: true,
            })
            .await?;
        } else {
            create!(Procurement {
                pr_number: &pr_number,
                app_reference: attributes.app_reference,
                title: attributes.title,
                description: attributes.description,
                other_description: attributes.other_description,
                category: attributes.category,
                procurement_mode: attributes.procurement_mode,
                negotiated_procurement_type: attributes.negotiated_procurement_type,
                office: attributes.office,
                end_user: attributes.end_user,
                fund_source: attributes.fund_source,
                prepared_by: attributes.prepared_by,
                abc_amount: attributes.abc_amount,
                delivery_location: attributes.delivery_location,
                delivery_date: attributes.delivery_date,
                delivery_term_days: attributes.delivery_term_days,
                bac_resolution_number: attributes.bac_resolution_number,
                bac_resolution_date: attributes.bac_resolution_date,
                philgeps_reference: attributes.philgeps_reference,
                philgeps_posting_date: attributes.philgeps_posting_date,
                approved_by: attributes.approved_by,
                approval_date: attributes.approval_date,
                user_id: attributes.user_id,
                user_address: attributes.user_address,
                current_status: attributes.current_status,
                initiated_at: attributes.initiated_at,
                metadata_txid,
                blockchain_write_status: "done",
                is_blockchain_verified: true,
                ..
            })
            .await?;
        }
        count += 1;
    }

    Ok(count)
}

async fn sync_stages(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<usize> {
    let mut count = 0;
    for item in stream_items(multichain, "procurement.status").await? {
        let Some(data) = item_data(&item) else { continue };
        if !matches_pr(&item, &data, pr_number) {
            continue;
        }
        let Some(pr_number) = text(&data, "pr_number") else {
            continue;
        };
        let Some(txid) = text(&item, "txid") else { continue };
        let stage = text(&data, "stage").unwrap_or_else(|| "unknown".to_owned());
        let status = text(&data, "current_status").unwrap_or_else(|| "unknown".to_owned());
        let mut procurement = procurement_for(&data, &pr_number).await?;
        let entered_at = timestamp(&data, "timestamp");
        let completed_at = data
            .get("metadata")
            .and_then(|metadata| timestamp_if_present(metadata, "marked_complete_at"));
        let metadata = data.get("metadata").filter(|value| !value.is_null()).cloned();
        let user_address = text(&data, "user_address");
        let user_name = text(&data, "user_name");
        let previous_status = text(&data, "previous_status");
        let mut existing = ProcurementStage::query()
            .filter(ProcurementStage::txid.eq(Some(txid.clone())))
            .first()
            .await?;

        if let Some(existing) = &mut existing {
            update!(existing {
                procurement_id: procurement.id,
                stage: stage.clone(),
                status: status.clone(),
                previous_status: previous_status.clone(),
                entered_at,
                completed_at,
                user_address: user_address.clone(),
                user_name: user_name.clone(),
                metadata: metadata.clone(),
                is_blockchain_verified: true,
            })
            .await?;
        } else {
            create!(ProcurementStage {
                procurement_id: procurement.id,
                stage: &stage,
                status: &status,
                previous_status: previous_status.clone(),
                entered_at,
                completed_at,
                user_address,
                user_name,
                metadata,
                txid: Some(txid.clone()),
                is_blockchain_verified: true,
                has_breach: false,
                ..
            })
            .await?;
        }

        update!(procurement {
            current_stage: Some(stage),
            current_status: Some(status),
            previous_status,
            status_txid: Some(txid.clone()),
            txid: Some(txid),
            blockchain_write_status: "done",
            blockchain_write_error: None::<String>,
            is_blockchain_verified: true,
        })
        .await?;
        count += 1;
    }

    Ok(count)
}

async fn sync_documents(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<usize> {
    let mut count = 0;
    for item in stream_items(multichain, "procurement.documents").await? {
        let Some(data) = item_data(&item) else { continue };
        if !matches_pr(&item, &data, pr_number) {
            continue;
        }
        let Some(pr_number) = text(&data, "pr_number") else {
            continue;
        };
        let Some(file_key) = text(&data, "file_key") else {
            continue;
        };
        let mut procurement = procurement_for(&data, &pr_number).await?;
        let filename = text(&data, "file_name")
            .or_else(|| text(&data, "filename"))
            .unwrap_or_else(|| "unknown".to_owned());
        let data_txid = text(&data, "data_txid").or_else(|| text(&item, "txid"));
        let uploaded_at = timestamp(&data, "timestamp");
        let document_type = text(&data, "document_type").unwrap_or_else(|| "unknown".to_owned());
        let stage = text(&data, "stage").unwrap_or_else(|| "unknown".to_owned());
        let hash = text(&data, "hash").unwrap_or_default();
        let uploaded_by = text(&data, "uploaded_by").unwrap_or_else(|| "Blockchain sync".to_owned());
        let description = text(&data, "description");
        let user_address = text(&data, "user_address");
        let mime_type = text(&data, "mime_type");
        let file_size = data["file_size"]
            .as_i64()
            .unwrap_or_else(|| data["size"].as_i64().unwrap_or_default());
        let storage_path = text(&data, "storage_path").unwrap_or_else(|| file_key.clone());
        let mut existing = ProcurementDocument::query()
            .filter(ProcurementDocument::file_key.eq(&file_key))
            .first()
            .await?;

        if let Some(existing) = &mut existing {
            update!(existing {
                procurement_id: procurement.id,
                document_type: document_type.clone(),
                stage: stage.clone(),
                filename: filename.clone(),
                storage_path: storage_path.clone(),
                mime_type: mime_type.clone(),
                file_size,
                hash: hash.clone(),
                description: description.clone(),
                uploaded_by: uploaded_by.clone(),
                user_address: user_address.clone(),
                txid: data_txid.clone(),
                blockchain_write_status: "done",
                blockchain_write_error: None::<String>,
                is_blockchain_verified: true,
                is_active: true,
                uploaded_at,
            })
            .await?;
        } else {
            create!(ProcurementDocument {
                procurement_id: procurement.id,
                document_type: &document_type,
                stage: &stage,
                filename: &filename,
                file_key: &file_key,
                storage_path: &storage_path,
                mime_type,
                file_size,
                hash: &hash,
                description,
                uploaded_by: &uploaded_by,
                user_address,
                txid: data_txid,
                blockchain_write_status: "done",
                is_blockchain_verified: true,
                has_breach: false,
                is_active: true,
                uploaded_at,
                ..
            })
            .await?;
            update!(procurement {
                documents_count: procurement.documents_count + 1
            })
            .await?;
        }
        count += 1;
    }

    Ok(count)
}

async fn sync_events(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<usize> {
    let mut count = 0;
    for item in stream_items(multichain, "procurement.events").await? {
        let Some(data) = item_data(&item) else { continue };
        if !matches_pr(&item, &data, pr_number) {
            continue;
        }
        let Some(pr_number) = text(&data, "pr_number") else {
            continue;
        };
        if pr_number == "system" {
            continue;
        }
        let Some(txid) = text(&item, "txid") else { continue };
        let procurement = procurement_for(&data, &pr_number).await?;
        let event_type = text(&data, "event_type").unwrap_or_else(|| "unknown".to_owned());
        let category = text(&data, "category").unwrap_or_else(|| "general".to_owned());
        let severity = text(&data, "severity").unwrap_or_else(|| "info".to_owned());
        let details = text(&data, "details").unwrap_or_default();
        let stage = text(&data, "stage").unwrap_or_else(|| "unknown".to_owned());
        let document_count = data["document_count"].as_i64().unwrap_or_default() as i32;
        let user_address = text(&data, "user_address");
        let user_name = text(&data, "user_name");
        let metadata = data.get("metadata").filter(|value| !value.is_null()).cloned();
        let occurred_at = timestamp(&data, "timestamp");
        let mut existing = ProcurementEvent::query()
            .filter(ProcurementEvent::txid.eq(Some(txid.clone())))
            .first()
            .await?;

        if let Some(existing) = &mut existing {
            update!(existing {
                procurement_id: procurement.id,
                event_type: event_type.clone(),
                category: category.clone(),
                severity: severity.clone(),
                details: details.clone(),
                stage: stage.clone(),
                document_count,
                user_address: user_address.clone(),
                user_name: user_name.clone(),
                metadata: metadata.clone(),
                occurred_at,
                is_blockchain_verified: true,
            })
            .await?;
        } else {
            create!(ProcurementEvent {
                procurement_id: procurement.id,
                event_type: &event_type,
                category: &category,
                severity: &severity,
                details: &details,
                stage: &stage,
                document_count,
                user_address,
                user_name,
                txid: Some(txid),
                is_blockchain_verified: true,
                has_breach: false,
                metadata,
                occurred_at,
                ..
            })
            .await?;
        }
        count += 1;
    }

    Ok(count)
}

async fn sync_document_corrections(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<usize> {
    let mut count = 0;
    for item in stream_items(multichain, "procurement.corrections").await? {
        let Some(data) = item_data(&item) else { continue };
        if !matches_pr(&item, &data, pr_number) {
            continue;
        }
        let Some(pr_number) = text(&data, "pr_number") else {
            continue;
        };
        let Some(txid) = text(&item, "txid") else { continue };
        let procurement = procurement_for(&data, &pr_number).await?;
        let correction_type = text(&data, "correction_type").unwrap_or_else(|| "unknown".to_owned());
        let action = text(&data, "action").unwrap_or_else(|| "correct".to_owned());
        let reason = text(&data, "reason").unwrap_or_default();
        let original_txid = text(&data, "original_txid").unwrap_or_default();
        let original_document_hash = text(&data, "original_document_hash").unwrap_or_default();
        let corrected_by = actor_text(&data, "corrected_by").unwrap_or_else(|| "Blockchain sync".to_owned());
        let user_address = text(&data, "user_address");
        let corrected_metadata = data.get("corrected_metadata").filter(|value| !value.is_null()).cloned();
        let corrected_at = timestamp(&data, "timestamp");
        let mut existing = ProcurementDocumentCorrection::query()
            .filter(ProcurementDocumentCorrection::txid.eq(Some(txid.clone())))
            .first()
            .await?;

        if let Some(existing) = &mut existing {
            update!(existing {
                procurement_id: procurement.id,
                correction_type: correction_type.clone(),
                action: action.clone(),
                reason: reason.clone(),
                original_txid: original_txid.clone(),
                original_document_hash: original_document_hash.clone(),
                corrected_by: corrected_by.clone(),
                user_address: user_address.clone(),
                corrected_metadata: corrected_metadata.clone(),
                blockchain_write_status: "done",
                blockchain_write_error: None::<String>,
                job_id: None::<String>,
                corrected_at,
            })
            .await?;
        } else {
            create!(ProcurementDocumentCorrection {
                procurement_id: procurement.id,
                correction_type: &correction_type,
                action: &action,
                reason: &reason,
                original_txid: &original_txid,
                original_document_hash: &original_document_hash,
                corrected_by: &corrected_by,
                user_address,
                txid: Some(txid),
                corrected_metadata,
                blockchain_write_status: "done",
                blockchain_write_error: None::<String>,
                job_id: None::<String>,
                corrected_at,
                ..
            })
            .await?;
        }
        count += 1;
    }

    Ok(count)
}

async fn sync_archives(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<usize> {
    let mut count = 0;
    for item in stream_items(multichain, "procurement.archive").await? {
        let Some(data) = item_data(&item) else { continue };
        if !matches_pr(&item, &data, pr_number) {
            continue;
        }
        let pr_number = text(&data, "pr_number").or_else(|| item["keys"][0].as_str().map(str::to_owned));
        let Some(pr_number) = pr_number else { continue };
        let Some(txid) = text(&item, "txid") else { continue };
        let procurement = procurement_for(&data, &pr_number).await?;
        let action = text(&data, "action").unwrap_or_else(|| "archive".to_owned());
        let reason = text(&data, "reason");
        let user_address = text(&data, "user_address");
        let user_id = text(&data, "user_id").and_then(|value| value.parse::<i64>().ok());
        let archived_at = timestamp(&data, "timestamp");
        let mut existing = ProcurementArchive::query()
            .filter(ProcurementArchive::txid.eq(Some(txid.clone())))
            .first()
            .await?;

        if let Some(existing) = &mut existing {
            update!(existing {
                procurement_id: procurement.id,
                action: action.clone(),
                reason: reason.clone(),
                user_address: user_address.clone(),
                user_id,
                archived_at,
                is_blockchain_verified: true,
            })
            .await?;
        } else {
            create!(ProcurementArchive {
                procurement_id: procurement.id,
                action: &action,
                reason,
                user_address,
                user_id,
                txid: Some(txid),
                data_hash: None::<String>,
                blockchain_hash: None::<String>,
                is_blockchain_verified: true,
                last_verified_at: Some(laravel::now()),
                has_breach: false,
                archived_at,
                ..
            })
            .await?;
        }
        count += 1;
    }

    Ok(count)
}

async fn sync_metadata_corrections(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<usize> {
    let mut count = 0;
    for item in stream_items(multichain, "procurement.metadata.corrections").await? {
        let Some(data) = item_data(&item) else { continue };
        if !matches_pr(&item, &data, pr_number) {
            continue;
        }
        let Some(pr_number) = text(&data, "pr_number") else {
            continue;
        };
        let Some(txid) = text(&item, "txid") else { continue };
        let procurement = procurement_for(&data, &pr_number).await?;
        let correction_type = text(&data, "correction_type").unwrap_or_else(|| "metadata".to_owned());
        let reason = text(&data, "reason").unwrap_or_default();
        let corrected_by = text(&data, "corrected_by").unwrap_or_else(|| "Blockchain sync".to_owned());
        let user_address = text(&data, "user_address");
        let corrected_at = timestamp(&data, "timestamp");
        let original_values = data
            .get("original_values")
            .cloned()
            .unwrap_or_else(|| prefixed_values(&data, "original_"));
        let corrected_values = data
            .get("corrected_values")
            .cloned()
            .unwrap_or_else(|| prefixed_values(&data, "corrected_"));
        let changed_fields = data.get("changed_fields").cloned().unwrap_or(Value::Null);
        let mut existing = ProcurementMetadataCorrection::query()
            .filter(ProcurementMetadataCorrection::txid.eq(Some(txid.clone())))
            .first()
            .await?;

        if let Some(existing) = &mut existing {
            update!(existing {
                procurement_id: procurement.id,
                correction_type: correction_type.clone(),
                reason: reason.clone(),
                corrected_by: corrected_by.clone(),
                user_address: user_address.clone(),
                original_values: original_values.clone(),
                corrected_values: corrected_values.clone(),
                changed_fields: changed_fields.clone(),
                corrected_at,
                is_blockchain_verified: true,
            })
            .await?;
        } else {
            create!(ProcurementMetadataCorrection {
                procurement_id: procurement.id,
                correction_type: &correction_type,
                reason: &reason,
                corrected_by: &corrected_by,
                user_address,
                original_values,
                corrected_values,
                changed_fields,
                txid: Some(txid),
                is_blockchain_verified: true,
                has_breach: false,
                corrected_at,
                ..
            })
            .await?;
        }
        count += 1;
    }

    Ok(count)
}

async fn sync_files(multichain: &MultiChain, pr_number: Option<&str>) -> laravel::Result<usize> {
    let mut count = 0;
    for item in stream_items(multichain, "File.metadata").await? {
        let Some(data) = item_data(&item) else { continue };
        if !matches_pr(&item, &data, pr_number) {
            continue;
        }
        let Some(file_key) = text(&data, "file_key") else {
            continue;
        };
        let filename = text(&data, "filename").unwrap_or_else(|| "unknown".to_owned());
        let mime_type = text(&data, "mime_type").unwrap_or_else(|| "application/octet-stream".to_owned());
        let size = data["size"].as_i64().unwrap_or_default();
        let hash = text(&data, "hash").unwrap_or_default();
        let storage_method = text(&data, "storage_method").unwrap_or_else(|| "blockchain".to_owned());
        let data_hash = file_data_hash(&file_key, &filename, &mime_type, size, &hash, &storage_method);
        let data_txid = text(&data, "data_txid");
        let data_key = text(&data, "data_key").or_else(|| item["keys"][0].as_str().map(str::to_owned));
        let pr_number = text(&data, "pr_number");
        let stage = text(&data, "stage");
        let document_type = text(&data, "document_type");
        let txid = text(&item, "txid");
        let stored_at = timestamp(&data, "stored_at");
        let additional_metadata = additional_metadata(&data);
        let mut existing = BlockchainFile::query()
            .filter(BlockchainFile::file_key.eq(&file_key))
            .first()
            .await?;

        if let Some(existing) = &mut existing {
            update!(existing {
                filename: filename.clone(),
                mime_type: mime_type.clone(),
                size,
                hash: hash.clone(),
                storage_method: storage_method.clone(),
                data_txid: data_txid.clone(),
                data_key: data_key.clone(),
                pr_number: pr_number.clone(),
                stage: stage.clone(),
                document_type: document_type.clone(),
                txid: txid.clone(),
                data_hash: Some(data_hash.clone()),
                blockchain_hash: Some(data_hash.clone()),
                is_blockchain_verified: true,
                last_verified_at: Some(laravel::now()),
                additional_metadata: additional_metadata.clone(),
                stored_at,
            })
            .await?;
        } else {
            create!(BlockchainFile {
                file_key: &file_key,
                filename: &filename,
                mime_type: &mime_type,
                size,
                hash: &hash,
                storage_method: &storage_method,
                data_txid,
                data_key,
                pr_number,
                stage,
                document_type,
                txid,
                data_hash: Some(data_hash.clone()),
                blockchain_hash: Some(data_hash),
                is_blockchain_verified: true,
                last_verified_at: Some(laravel::now()),
                has_breach: false,
                additional_metadata,
                stored_at,
                ..
            })
            .await?;
        }
        count += 1;
    }

    Ok(count)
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

pub fn file_data_hash(
    file_key: &str,
    filename: &str,
    mime_type: &str,
    size: i64,
    hash: &str,
    storage_method: &str,
) -> String {
    let payload = BlockchainFileHash {
        file_key,
        filename,
        mime_type,
        size,
        hash,
        storage_method,
    };
    format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&payload).expect("file metadata is serializable"))
    )
}

fn matches_pr(item: &Value, data: &Value, pr_number: Option<&str>) -> bool {
    let Some(pr_number) = pr_number else { return true };
    let record_pr = text(data, "pr_number");
    let item_key = item["keys"]
        .as_array()
        .and_then(|keys| keys.first())
        .and_then(Value::as_str);
    let file_pr = text(data, "file_key").and_then(|file_key| file_key.split('/').next().map(str::to_owned));

    record_pr.as_deref() == Some(pr_number) || item_key == Some(pr_number) || file_pr.as_deref() == Some(pr_number)
}

async fn stream_items(multichain: &MultiChain, stream: &str) -> laravel::Result<Vec<Value>> {
    let mut items = multichain.list_stream_items(stream, true, ITEM_LIMIT, 0).await?;
    items.sort_by_key(|item| {
        item["blocktime"]
            .as_i64()
            .or_else(|| item["blocktime"].as_u64().map(|value| value as i64))
            .unwrap_or_default()
    });
    Ok(items)
}

fn item_data(item: &Value) -> Option<Value> {
    let value = item.pointer("/data/json").or_else(|| item.get("data"))?;
    match value {
        Value::Object(_) => Some(value.clone()),
        Value::String(value) => serde_json::from_str(value).ok(),
        _ => None,
    }
}

async fn procurement_for(data: &Value, pr_number: &str) -> laravel::Result<Procurement> {
    if let Some(procurement) = Procurement::query()
        .filter(Procurement::pr_number.eq(pr_number))
        .first()
        .await?
    {
        return Ok(procurement);
    }

    let title = text(data, "procurement_title").unwrap_or_else(|| pr_number.to_owned());
    let category = text(data, "category").unwrap_or_else(|| "goods".to_owned());
    let procurement_mode = text(data, "procurement_mode").unwrap_or_else(|| "competitive_bidding".to_owned());
    create!(Procurement {
        pr_number,
        title,
        category,
        procurement_mode,
        abc_amount: Decimal::from(0),
        current_stage: text(data, "stage"),
        current_status: text(data, "current_status"),
        user_id: user_id(data),
        user_address: text(data, "user_address"),
        blockchain_write_status: "done",
        is_blockchain_verified: true,
        ..
    })
    .await
}

struct ProcurementAttributes {
    app_reference: Option<String>,
    title: String,
    description: Option<String>,
    other_description: Option<String>,
    category: String,
    procurement_mode: String,
    negotiated_procurement_type: Option<String>,
    office: Option<String>,
    end_user: Option<String>,
    fund_source: Option<String>,
    prepared_by: Option<String>,
    abc_amount: Decimal,
    delivery_location: Option<String>,
    delivery_date: Option<Date>,
    delivery_term_days: Option<i32>,
    bac_resolution_number: Option<String>,
    bac_resolution_date: Option<Date>,
    philgeps_reference: Option<String>,
    philgeps_posting_date: Option<Date>,
    approved_by: Option<String>,
    approval_date: Option<Date>,
    user_id: Option<String>,
    user_address: Option<String>,
    current_status: Option<String>,
    initiated_at: Option<Timestamp>,
}

impl ProcurementAttributes {
    fn from_metadata(data: &Value, title: &str, abc_amount: Decimal) -> Self {
        Self {
            app_reference: text(data, "app_reference"),
            title: title.to_owned(),
            description: text(data, "description"),
            other_description: text(data, "other_description"),
            category: text(data, "category").unwrap_or_else(|| "goods".to_owned()),
            procurement_mode: text(data, "procurement_mode").unwrap_or_else(|| "competitive_bidding".to_owned()),
            negotiated_procurement_type: text(data, "negotiated_procurement_type"),
            office: text(data, "office"),
            end_user: text(data, "end_user"),
            fund_source: text(data, "funding_source"),
            prepared_by: text(data, "prepared_by"),
            abc_amount,
            delivery_location: text(data, "delivery_location"),
            delivery_date: date(data, "delivery_date"),
            delivery_term_days: data["delivery_term_days"].as_i64().map(|value| value as i32),
            bac_resolution_number: text(data, "bac_resolution_number"),
            bac_resolution_date: date(data, "bac_resolution_date"),
            philgeps_reference: text(data, "philgeps_reference"),
            philgeps_posting_date: date(data, "philgeps_posting_date"),
            approved_by: text(data, "approved_by"),
            approval_date: date(data, "approval_date"),
            user_id: user_id(data),
            user_address: text(data, "user_address"),
            current_status: text(data, "current_status").or_else(|| text(data, "status")),
            initiated_at: timestamp_if_present(data, "created_at"),
        }
    }
}

fn text(data: &Value, key: &str) -> Option<String> {
    scalar_text(data.get(key)?)
}

fn scalar_text(value: &Value) -> Option<String> {
    match value {
        Value::String(value) if !value.is_empty() => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn actor_text(data: &Value, key: &str) -> Option<String> {
    let value = data.get(key)?;
    scalar_text(value.get("name").or_else(|| value.get("id")).unwrap_or(value))
}

fn user_id(data: &Value) -> Option<String> {
    let value = data.get("user_id")?;
    scalar_text(value.get("id").unwrap_or(value))
}

fn decimal(data: &Value, key: &str) -> Decimal {
    text(data, key)
        .and_then(|value| value.parse().ok())
        .unwrap_or_else(|| Decimal::from(0))
}

fn date(data: &Value, key: &str) -> Option<Date> {
    text(data, key).and_then(|value| value.parse().ok())
}

fn timestamp(data: &Value, key: &str) -> Timestamp {
    timestamp_if_present(data, key).unwrap_or_else(|| laravel::now().timestamp())
}

fn timestamp_if_present(data: &Value, key: &str) -> Option<Timestamp> {
    text(data, key).and_then(|value| value.parse().ok())
}

fn additional_metadata(data: &Value) -> Option<Value> {
    const BASE_FIELDS: &[&str] = &[
        "filename",
        "file_key",
        "data_txid",
        "data_key",
        "mime_type",
        "size",
        "hash",
        "storage_method",
        "stored_at",
        "pr_number",
        "stage",
        "document_type",
    ];
    let metadata = data
        .as_object()?
        .iter()
        .filter(|(key, _)| !BASE_FIELDS.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect::<serde_json::Map<_, _>>();
    (!metadata.is_empty()).then_some(Value::Object(metadata))
}

fn prefixed_values(data: &Value, prefix: &str) -> Value {
    let values = data
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(key, value)| key.strip_prefix(prefix).map(|key| (key.to_owned(), value.clone())))
        .collect::<serde_json::Map<_, _>>();
    Value::Object(values)
}
