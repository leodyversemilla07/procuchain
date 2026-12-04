use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct ProcurementMetadataCorrection {
    pub id: i64,
    pub procurement_id: i64,
    pub correction_type: String,
    pub reason: String,
    pub corrected_by: String,
    pub user_address: Option<String>,
    pub original_values: Value,
    pub corrected_values: Value,
    pub changed_fields: Value,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_hash: Option<String>,
    pub last_verified_at: Option<Timestamp>,
    #[default]
    pub is_blockchain_verified: bool,
    #[default]
    pub has_breach: bool,
    pub corrected_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
