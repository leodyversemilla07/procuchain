use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct PushSubscription {
    pub id: i64,
    pub user_id: i64,
    pub endpoint: String,
    pub public_key: Option<String>,
    #[serde(skip)]
    pub auth_token: Option<Encrypted<String>>,
    pub content_encoding: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
