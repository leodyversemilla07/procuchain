use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct ProcurementStage {
    pub id: i64,
    pub procurement_id: i64,
    pub stage: String,
    pub status: String,
    pub previous_status: Option<String>,
    pub entered_at: Timestamp,
    pub completed_at: Option<Timestamp>,
    pub user_address: Option<String>,
    pub user_name: Option<String>,
    pub metadata: Option<Value>,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_hash: Option<String>,
    pub last_verified_at: Option<Timestamp>,
    pub is_blockchain_verified: bool,
    pub has_breach: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
