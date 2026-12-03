use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct BlockchainFile {
    pub id: i64,
    pub file_key: String,
    pub filename: String,
    pub mime_type: String,
    pub size: i64,
    pub hash: String,
    pub storage_method: String,
    pub data_txid: Option<String>,
    pub data_key: Option<String>,
    pub pr_number: Option<String>,
    pub stage: Option<String>,
    pub document_type: Option<String>,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_hash: Option<String>,
    #[default]
    pub is_blockchain_verified: bool,
    pub last_verified_at: Option<Timestamp>,
    #[default]
    pub has_breach: bool,
    pub additional_metadata: Option<Value>,
    pub stored_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
