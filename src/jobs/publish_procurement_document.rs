use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::queue::{Attempt, Queueable, job};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::models::{Procurement, ProcurementDocument, ProcurementStage};
use crate::services::{blockchain_jobs, multichain::MultiChain, notifications, streams};

#[derive(Queueable)]
pub struct PublishProcurementDocument {
    pub procurement: Procurement,
    pub document: ProcurementDocument,
    /// The user who uploaded the document, told when the write fails.
    pub user_id: Option<i64>,
}

#[job(
    name = "procurements.documents.publish",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 300.seconds(),
)]
impl PublishProcurementDocument {
    pub async fn handle(self, attempt: &Attempt, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let document_job_id = self.document.job_id.clone();

        if let Err(error) = blockchain_jobs::mark_retry_if_needed(
            attempt,
            document_job_id.as_deref(),
            procurement_id,
            "Retrying the blockchain write.",
        )
        .await
        {
            tracing::warn!(%error, "Failed to store retrying document job status");
        }

        let mut document = self.document;
        let bytes = laravel::storage::get_with_limit(&document.storage_path, 50 * 1024 * 1024).await?;
        let data_key = document.file_key.replace('/', "_");
        let (file_txid, file_metadata_txid) = if bytes.len() <= 1_572_864 {
            let txid = multichain
                .publish_multi(
                    streams::FILE_DATA,
                    json!([
                        {
                            "key": data_key,
                            "data": hex(&bytes),
                            "for": streams::FILE_DATA
                        },
                        {
                            "key": data_key,
                            "data": { "json": {
                                "file_key": document.file_key,
                                "filename": document.filename,
                                "mime_type": document.mime_type,
                                "size": document.file_size,
                                "hash": document.hash,
                                "storage_method": "on_chain",
                                "data_txid": "BATCH_TXID"
                            }},
                            "for": streams::FILE_METADATA
                        }
                    ]),
                )
                .await?;
            (txid.clone(), txid)
        } else {
            let chunks: Vec<_> = bytes.chunks(1_048_576).collect();
            let mut chunk_txids = Vec::with_capacity(chunks.len());
            for (index, chunk) in chunks.iter().enumerate() {
                let chunk_key = format!("{data_key}_chunk_{index}");
                let mut chunk_hash = Sha256::new();
                chunk_hash.update(chunk);
                let txid = multichain
                    .publish_multi(
                        streams::FILE_CHUNKS,
                        json!([
                            {
                                "key": chunk_key,
                                "data": hex(chunk),
                                "for": streams::FILE_CHUNKS
                            },
                            {
                                "key": format!("{chunk_key}_meta"),
                                "data": { "json": {
                                    "file_key": document.file_key,
                                    "chunk_index": index,
                                    "total_chunks": chunks.len(),
                                    "chunk_hash": format!("{:x}", chunk_hash.finalize()),
                                    "chunk_size": chunk.len()
                                }},
                                "for": streams::FILE_CHUNKS
                            }
                        ]),
                    )
                    .await?;
                chunk_txids.push(json!({ "txid": txid, "index": index, "key": chunk_key }));
            }
            let file_data_txid = chunk_txids
                .first()
                .and_then(|item| item["txid"].as_str())
                .unwrap_or_default()
                .to_owned();
            let file_metadata_txid = multichain
                .publish(
                    streams::FILE_METADATA,
                    &data_key,
                    json!({ "json": {
                        "file_key": document.file_key,
                        "filename": document.filename,
                        "mime_type": document.mime_type,
                        "size": document.file_size,
                        "hash": document.hash,
                        "storage_method": "on_chain_chunked",
                        "data_txid": file_data_txid,
                        "chunk_txids": chunk_txids
                    }}),
                )
                .await?;
            (file_data_txid, file_metadata_txid)
        };

        let document_txid = multichain
            .publish(
                "procurement.documents",
                &self.procurement.pr_number,
                json!({ "json": {
                    "pr_number": self.procurement.pr_number,
                    "procurement_title": self.procurement.title,
                    "user_address": document.user_address,
                    "stage": document.stage,
                    "status": self.procurement.current_status,
                    "document_type": document.document_type,
                    "file_key": document.file_key,
                    "file_name": document.filename,
                    "file_size": document.file_size,
                    "mime_type": document.mime_type,
                    "hash": document.hash,
                    "data_txid": file_txid,
                    "metadata_txid": file_metadata_txid,
                    "uploaded_by": document.uploaded_by,
                    "timestamp": document.uploaded_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                    "description": document.description
                }}),
            )
            .await?;
        let published_at = laravel::now();
        let status = self
            .procurement
            .current_status
            .as_deref()
            .unwrap_or("procurement_initiated");
        let status_txid = multichain
            .publish(
                "procurement.status",
                &self.procurement.pr_number,
                json!({ "json": {
                    "pr_number": self.procurement.pr_number,
                    "procurement_title": self.procurement.title,
                    "stage": document.stage,
                    "current_status": status,
                    "user_address": document.user_address,
                    "timestamp": published_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                    "previous_status": null,
                    "metadata": {
                        "documents_uploaded": 1,
                        "uploaded_at": published_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                        "progressive_upload": true,
                    }
                }}),
            )
            .await?;
        let event_key = format!(
            "{}_{}",
            self.procurement.pr_number,
            self.procurement.title.to_lowercase().replace(' ', "_")
        );
        multichain
            .publish(
                "procurement.events",
                &event_key,
                json!({ "json": {
                    "pr_number": self.procurement.pr_number,
                    "procurement_title": self.procurement.title,
                    "stage": document.stage,
                    "event_type": "document_upload",
                    "category": "document",
                    "severity": "info",
                    "details": format!("Document uploaded: {} ({})", document.document_type, document.filename),
                    "document_count": 1,
                    "user_address": document.user_address,
                    "timestamp": published_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                    "metadata": { "filename": document.filename }
                }}),
            )
            .await?;

        create!(ProcurementStage {
            procurement_id: self.procurement.id,
            stage: &document.stage,
            status,
            previous_status: self.procurement.previous_status.as_deref(),
            entered_at: published_at,
            completed_at: None::<laravel::time::Timestamp>,
            user_address: document.user_address.as_deref(),
            user_name: &document.uploaded_by,
            metadata: Some(json!({ "documents_uploaded": 1, "progressive_upload": true })),
            txid: Some(&status_txid),
            is_blockchain_verified: false,
            has_breach: false,
            ..
        })
        .await?;

        update!(document {
            txid: Some(file_txid.clone()),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        let mut procurement = self.procurement;
        update!(procurement {
            documents_count: procurement.documents_count + 1,
            current_stage: Some(document.stage.clone()),
            status_txid: Some(status_txid.clone()),
            txid: Some(status_txid),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        tracing::debug!(%document_txid, "Published procurement document metadata");

        laravel::storage::delete(&document.storage_path).await?;

        let result = json!({
            "document_id": document.id,
            "filename": document.filename,
            "txid": file_txid,
        });
        if let Err(error) =
            blockchain_jobs::complete_attempt(attempt, document_job_id.as_deref(), procurement_id, result).await
        {
            tracing::warn!(%error, "Failed to store completed document job status");
        }

        Ok(())
    }

    pub async fn failed(self, error: &laravel::Error, attempt: &Attempt) -> laravel::Result<()> {
        let procurement_id = self.procurement.id;
        let document_job_id = self.document.job_id.clone();
        let pr_number = self.procurement.pr_number.clone();
        let user_id = self.user_id;
        let mut document = self.document;
        let message = error.to_string();
        update!(document {
            blockchain_write_status: "failed".to_owned(),
            blockchain_write_error: Some(message.chars().take(200).collect::<String>()),
        })
        .await?;
        let mut procurement = Procurement::find_or_fail(document.procurement_id).await?;
        update!(procurement {
            blockchain_write_status: "failed".to_owned(),
            blockchain_write_error: Some(message.chars().take(200).collect::<String>()),
        })
        .await?;
        laravel::storage::delete(&document.storage_path).await?;

        if let Err(error) =
            blockchain_jobs::fail_attempt(attempt, document_job_id.as_deref(), procurement_id, &message).await
        {
            tracing::warn!(%error, "Failed to store failed document job status");
        }

        if let Err(error) = notifications::blockchain_job_failed(
            user_id,
            "upload_document",
            &pr_number,
            document_job_id.as_deref().unwrap_or_default(),
            &message,
        )
        .await
        {
            tracing::warn!(%error, "Failed to notify the user about the failed blockchain job");
        }

        Ok(())
    }
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}
