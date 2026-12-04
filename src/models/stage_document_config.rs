use laravel::model::model;
use serde_json::Value;

#[model]
pub struct StageDocumentConfig {
    pub id: i64,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_synced_at: Option<laravel::time::Timestamp>,
    pub stage: String,
    pub procurement_mode: String,
    pub stage_display_name: String,
    pub required_documents: Value,
    pub optional_documents: Option<Value>,
    pub is_active: bool,
    pub updated_by: Option<i64>,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,
}
