use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct ProcurementEvent {
    pub id: i64,
    pub procurement_id: i64,
    pub event_type: String,
    pub category: String,
    pub severity: String,
    pub details: String,
    pub stage: String,
    #[default]
    pub document_count: i32,
    pub user_address: Option<String>,
    pub user_name: Option<String>,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_hash: Option<String>,
    pub last_verified_at: Option<Timestamp>,
    #[default]
    pub is_blockchain_verified: bool,
    #[default]
    pub has_breach: bool,
    pub metadata: Option<Value>,
    pub occurred_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
