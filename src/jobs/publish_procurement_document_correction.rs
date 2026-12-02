use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use serde_json::{Value, json};

use crate::models::{Procurement, ProcurementDocumentCorrection};
use crate::services::multichain::MultiChain;

#[derive(Queueable)]
pub struct PublishProcurementDocumentCorrection {
    pub procurement: Procurement,
    pub correction: ProcurementDocumentCorrection,
    pub corrected_file_path: Option<String>,
    pub corrected_filename: Option<String>,
    pub corrected_mime_type: Option<String>,
    pub corrected_file_size: Option<i64>,
    pub corrected_file_hash: Option<String>,
    pub corrected_file_key: Option<String>,
}

#[job(
    name = "procurements.documents.correct",
    tries = 3,
    backoff = [10.seconds(), 30.seconds()],
    timeout = 300.seconds(),
)]
impl PublishProcurementDocumentCorrection {
    pub async fn handle(mut self, multichain: Inject<MultiChain>) -> laravel::Result<()> {
        let corrected_metadata = if let Some(path) = self.corrected_file_path.as_deref() {
            Some(
                publish_corrected_file(
                    &multichain,
                    path,
                    self.corrected_file_key.as_deref().unwrap_or_default(),
                    self.corrected_filename.as_deref().unwrap_or_default(),
                    self.corrected_mime_type.as_deref(),
                    self.corrected_file_size.unwrap_or_default(),
                    self.corrected_file_hash.as_deref().unwrap_or_default(),
                )
                .await?,
            )
        } else {
            None
        };

        let correction = &self.correction;
        let txid = multichain
            .publish(
                "procurement.corrections",
                &self.procurement.pr_number,
                json!({ "json": {
                    "pr_number": self.procurement.pr_number,
                    "procurement_title": self.procurement.title,
                    "original_txid": correction.original_txid,
                    "original_document_hash": correction.original_document_hash,
                    "correction_type": correction.correction_type,
                    "action": correction.action,
                    "reason": correction.reason,
                    "corrected_by": correction.corrected_by,
                    "user_address": correction.user_address,
                    "timestamp": correction.corrected_at.format("%Y-%m-%dT%H:%M:%S%:z"),
                    "corrected_metadata": corrected_metadata,
                }}),
            )
            .await?;

        update!(self.correction {
            txid: Some(txid),
            corrected_metadata: corrected_metadata.clone(),
            blockchain_write_status: "done".to_owned(),
            blockchain_write_error: None::<String>,
        })
        .await?;

        if let Some(path) = self.corrected_file_path.as_deref() {
            laravel::storage::delete(path).await?;
        }

        Ok(())
    }

    pub async fn failed(mut self, error: &laravel::Error) -> laravel::Result<()> {
        update!(self.correction {
            blockchain_write_status: "failed".to_owned(),
            blockchain_write_error: Some(error.to_string().chars().take(200).collect::<String>()),
        })
        .await?;
        if let Some(path) = self.corrected_file_path.as_deref() {
            laravel::storage::delete(path).await?;
        }
        Ok(())
    }
}

async fn publish_corrected_file(
    multichain: &MultiChain,
    path: &str,
    file_key: &str,
    filename: &str,
    mime_type: Option<&str>,
    file_size: i64,
    hash: &str,
) -> laravel::Result<Value> {
    let bytes = laravel::storage::get_with_limit(path, 50 * 1024 * 1024).await?;
    let data_key = file_key.replace('/', "_");
    let (data_txid, metadata_txid) = if bytes.len() <= 1_572_864 {
        let txid = multichain
            .publish_multi(
                "File.data",
                json!([
                    { "key": data_key, "data": hex(&bytes), "for": "File.data" },
                    { "key": data_key, "data": { "json": {
                        "file_key": file_key,
                        "filename": filename,
                        "mime_type": mime_type,
                        "size": file_size,
                        "hash": hash,
                        "storage_method": "on_chain",
                        "data_txid": "BATCH_TXID"
                    }}, "for": "File.metadata" }
                ]),
            )
            .await?;
        (txid.clone(), txid)
    } else {
        let chunks: Vec<_> = bytes.chunks(1_048_576).collect();
        let mut chunk_txids = Vec::with_capacity(chunks.len());
        for (index, chunk) in chunks.iter().enumerate() {
            let chunk_key = format!("{data_key}_chunk_{index}");
            let mut digest = sha2::Sha256::new();
            use sha2::Digest;
            digest.update(chunk);
            let txid = multichain
                .publish_multi(
                    "File.chunks",
                    json!([
                        { "key": chunk_key, "data": hex(chunk), "for": "File.chunks" },
                        { "key": format!("{chunk_key}_meta"), "data": { "json": {
                            "file_key": file_key,
                            "chunk_index": index,
                            "total_chunks": chunks.len(),
                            "chunk_hash": format!("{:x}", digest.finalize()),
                            "chunk_size": chunk.len()
                        }}, "for": "File.chunks" }
                    ]),
                )
                .await?;
            chunk_txids.push(json!({ "txid": txid, "index": index, "key": chunk_key }));
        }
        let first_txid = chunk_txids[0]["txid"].as_str().unwrap_or_default().to_owned();
        let metadata_txid = multichain
            .publish(
                "File.metadata",
                &data_key,
                json!({ "json": {
                    "file_key": file_key,
                    "filename": filename,
                    "mime_type": mime_type,
                    "size": file_size,
                    "hash": hash,
                    "storage_method": "on_chain_chunked",
                    "data_txid": first_txid,
                    "chunk_txids": chunk_txids
                }}),
            )
            .await?;
        (first_txid, metadata_txid)
    };

    Ok(json!({
        "file_name": filename,
        "file_size": file_size,
        "mime_type": mime_type,
        "file_key": file_key,
        "hash": hash,
        "data_txid": data_txid,
        "metadata_txid": metadata_txid,
    }))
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
