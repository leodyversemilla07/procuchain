use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct BlockedIp {
    pub id: i64,
    pub ip_address: String,
    pub blocked_by: Option<i64>,
    pub reason: Option<String>,
    pub expires_at: Option<Timestamp>,
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
