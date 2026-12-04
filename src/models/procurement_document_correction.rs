use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::{Procurement, User};

#[model]
pub struct ProcurementDocumentCorrection {
    pub id: i64,
    pub procurement_id: i64,
    pub correction_type: String,
    pub action: String,
    pub reason: String,
    pub original_txid: String,
    pub original_document_hash: String,
    pub corrected_by: String,
    pub user_address: Option<String>,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_hash: Option<String>,
    #[default]
    pub is_blockchain_verified: bool,
    pub last_verified_at: Option<Timestamp>,
    #[default]
    pub has_breach: bool,
    pub corrected_metadata: Option<Value>,
    #[default]
    pub blockchain_write_status: String,
    pub blockchain_write_error: Option<String>,
    pub job_id: Option<String>,
    pub corrected_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ProcurementDocumentCorrectionPolicy;

#[policy]
impl ProcurementDocumentCorrectionPolicy {
    pub fn create(user: &User, procurement: &Procurement) -> bool {
        matches!(user.role.as_deref(), Some("admin" | "bac_chairman"))
            || (user.role.as_deref() == Some("bac_secretariat")
                && procurement.user_id.as_deref() == Some(&user.id.to_string()))
    }
}
