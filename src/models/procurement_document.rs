use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;

use crate::models::{Procurement, ProcurementPolicy, User};

#[model]
pub struct ProcurementDocument {
    pub id: i64,
    pub procurement_id: i64,
    pub document_type: String,
    pub stage: String,
    pub filename: String,
    pub file_key: String,
    pub storage_path: String,
    pub mime_type: Option<String>,
    pub file_size: i64,
    pub hash: String,
    pub description: Option<String>,
    pub uploaded_by: String,
    pub user_address: Option<String>,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_hash: Option<String>,
    pub last_verified_at: Option<Timestamp>,
    #[default]
    pub blockchain_write_status: String,
    pub blockchain_write_error: Option<String>,
    pub job_id: Option<String>,
    #[default]
    pub is_blockchain_verified: bool,
    #[default]
    pub has_breach: bool,
    #[default]
    pub is_active: bool,
    pub uploaded_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

pub struct ProcurementDocumentPolicy;

#[policy]
impl ProcurementDocumentPolicy {
    pub fn view(user: &User, procurement: &Procurement) -> bool {
        ProcurementPolicy::view(user, procurement)
    }

    pub fn download(user: &User, procurement: &Procurement) -> bool {
        ProcurementPolicy::view(user, procurement)
    }

    pub fn upload(user: &User, procurement: &Procurement) -> bool {
        user.role.as_deref() == Some("bac_secretariat") && procurement.user_id.as_deref() == Some(&user.id.to_string())
    }

    pub fn correct(user: &User, procurement: &Procurement) -> bool {
        matches!(user.role.as_deref(), Some("admin" | "bac_chairman"))
            || (user.role.as_deref() == Some("bac_secretariat")
                && procurement.user_id.as_deref() == Some(&user.id.to_string()))
    }
}
