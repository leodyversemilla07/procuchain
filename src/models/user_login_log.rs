use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct UserLoginLog {
    pub id: i64,
    pub user_id: Option<i64>,
    pub ip_address: String,
    pub user_agent: Option<String>,
    pub device_type: Option<String>,
    pub browser: Option<String>,
    pub platform: Option<String>,
    pub location: Option<String>,
    pub successful: bool,
    pub login_at: Timestamp,
    pub logout_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
