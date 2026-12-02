use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct ProcurementArchive {
    pub id: i64,
    pub procurement_id: i64,
    pub action: String,
    pub reason: Option<String>,
    pub user_address: Option<String>,
    pub user_id: Option<i64>,
    pub txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_hash: Option<String>,
    #[default]
    pub is_blockchain_verified: bool,
    pub last_verified_at: Option<Timestamp>,
    #[default]
    pub has_breach: bool,
    pub archived_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
