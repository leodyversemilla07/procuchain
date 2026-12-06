use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;
use spatie_permission::HasRoles;

use crate::models::User;

#[model(table = "integrity_audit_logs")]
pub struct IntegrityViolationLog {
    pub id: i64,
    pub stream: String,
    pub stream_key: String,
    pub txid: Option<String>,
    pub revision_number: Option<i32>,
    pub parent_txid: Option<String>,
    pub violation_type: String,
    #[default]
    pub severity: String,
    pub field_differences: Option<Value>,
    pub mirror_snapshot: Option<Value>,
    pub chain_snapshot: Option<Value>,
    #[default]
    pub recovery_status: String,
    pub recovered_at: Option<Timestamp>,
    pub recovery_result: Option<Value>,
    pub record_id: Option<i64>,
    pub verification_run_id: Option<String>,
    #[default]
    pub source: String,
    pub revision_lineage: Option<Value>,
    pub created_at: Timestamp,
}

pub struct IntegrityViolationLogPolicy;

#[policy]
impl IntegrityViolationLogPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage users").await
    }

    pub async fn repair(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage users").await
    }
}
