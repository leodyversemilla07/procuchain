use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model(table = "document_views")]
pub struct DocumentViewLog {
    pub id: i64,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_synced_at: Option<Timestamp>,
    pub user_id: i64,
    pub file_key: String,
    pub pr_number: String,
    pub procurement_title: Option<String>,
    pub document_type: Option<String>,
    pub stage: Option<String>,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub view_duration: Option<i32>,
    pub metadata: Option<Value>,
    pub viewed_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
