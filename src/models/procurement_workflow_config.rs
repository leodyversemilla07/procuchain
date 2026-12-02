use laravel::model::model;
use serde_json::Value;

#[model]
pub struct ProcurementWorkflowConfig {
    pub id: i64,
    pub procurement_mode: String,
    pub display_name: String,
    pub description: Option<String>,
    pub stages: Value,
    pub optional_stages: Option<Value>,
    pub is_active: bool,
    pub updated_by: Option<i64>,
    pub created_at: laravel::time::Timestamp,
    pub updated_at: laravel::time::Timestamp,
}
