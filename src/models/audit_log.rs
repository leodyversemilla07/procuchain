use laravel::auth::policy;
use laravel::model::model;
use laravel::time::Timestamp;
use serde_json::Value;
use spatie_permission::HasRoles;

#[model]
pub struct AuditLog {
    pub id: i64,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_synced_at: Option<Timestamp>,
    pub user_id: Option<i64>,
    pub action: String,
    pub subject_type: Option<String>,
    pub subject_id: Option<String>,
    pub old_values: Option<Value>,
    pub new_values: Option<Value>,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: Timestamp,
}

pub struct AuditLogPolicy;

#[policy]
impl AuditLogPolicy {
    pub async fn view(user: &crate::models::User) -> laravel::Result<bool> {
        user.check_permission_to("manage users").await
    }
}
