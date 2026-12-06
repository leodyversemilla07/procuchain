use laravel::auth::policy;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::{Timestamp, civil::Date};
use serde_json::Value;
use spatie_permission::HasRoles;

use crate::models::User;

#[model]
pub struct Procurement {
    pub id: i64,
    pub pr_number: String,
    pub app_reference: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub other_description: Option<String>,
    pub category: String,
    pub procurement_mode: String,
    pub negotiated_procurement_type: Option<String>,
    pub office: Option<String>,
    pub end_user: Option<String>,
    pub fund_source: Option<String>,
    pub prepared_by: Option<String>,
    pub abc_amount: Decimal,
    pub delivery_location: Option<String>,
    pub delivery_date: Option<Date>,
    pub delivery_term_days: Option<i32>,
    pub bac_resolution_number: Option<String>,
    pub bac_resolution_date: Option<Date>,
    pub philgeps_reference: Option<String>,
    pub philgeps_posting_date: Option<Date>,
    pub approved_by: Option<String>,
    pub approval_date: Option<Date>,
    pub user_id: Option<String>,
    pub user_address: Option<String>,
    pub current_stage: Option<String>,
    pub current_status: Option<String>,
    pub previous_status: Option<String>,
    #[default]
    pub stage_progress: i32,
    #[default]
    pub documents_count: i32,
    pub initiated_at: Option<Timestamp>,
    pub txid: Option<String>,
    pub metadata_txid: Option<String>,
    pub status_txid: Option<String>,
    pub data_hash: Option<String>,
    pub blockchain_hash: Option<String>,
    pub last_verified_at: Option<Timestamp>,
    pub job_id: Option<String>,
    #[default]
    pub blockchain_write_status: String,
    pub blockchain_write_error: Option<String>,
    #[default]
    pub is_blockchain_verified: bool,
    #[default]
    pub has_breach: bool,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Procurement {
    pub fn blockchain_metadata(&self) -> Value {
        serde_json::json!({
            "pr_number": self.pr_number,
            "app_reference": self.app_reference,
            "title": self.title,
            "description": self.description,
            "abc_amount": self.abc_amount.to_string(),
            "funding_source": self.fund_source,
            "category": self.category,
            "procurement_mode": self.procurement_mode,
            "negotiated_procurement_type": self.negotiated_procurement_type,
            "office": self.office,
            "end_user": self.end_user,
            "prepared_by": self.prepared_by,
            "delivery_location": self.delivery_location,
            "delivery_date": self.delivery_date,
            "delivery_term_days": self.delivery_term_days,
            "bac_resolution_number": self.bac_resolution_number,
            "bac_resolution_date": self.bac_resolution_date,
            "philgeps_reference": self.philgeps_reference,
            "philgeps_posting_date": self.philgeps_posting_date,
            "approved_by": self.approved_by,
            "approval_date": self.approval_date,
            "status": self.current_status.as_deref().unwrap_or("draft"),
            "user_id": self.user_id,
            "user_address": self.user_address,
            "created_at": self.initiated_at,
        })
    }
}

pub struct ProcurementPolicy;

#[policy]
impl ProcurementPolicy {
    pub async fn initiate(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage procurement initiation").await
    }

    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("view procurement").await
    }

    pub async fn view(user: &User, procurement: &Procurement) -> laravel::Result<bool> {
        if !user.check_permission_to("view procurement").await? {
            return Ok(false);
        }

        if user.has_role("bac_secretariat").await? {
            return Ok(owns(user, procurement));
        }

        Ok(true)
    }

    pub async fn manage_stage(user: &User, procurement: &Procurement) -> laravel::Result<bool> {
        if !user.has_role("bac_secretariat").await?
            || !user
                .has_any_permission([
                    "manage procurement initiation",
                    "manage pre-procurement conference",
                    "manage bidding documents",
                    "manage pre-bid conference",
                    "manage supplemental bid bulletin",
                    "manage bid opening",
                    "manage bid evaluation",
                    "manage post-qualification",
                    "manage bac resolution",
                    "manage notice of award",
                    "manage performance bond contract po",
                    "manage notice to proceed",
                    "manage monitoring",
                    "manage completion",
                ])
                .await?
        {
            return Ok(false);
        }

        Ok(owns(user, procurement))
    }

    pub async fn archive(user: &User, procurement: &Procurement) -> laravel::Result<bool> {
        if !user.check_permission_to("manage procurements").await? {
            return Ok(false);
        }
        if user.has_role("bac_secretariat").await? {
            return Ok(owns(user, procurement));
        }
        Ok(true)
    }

    pub async fn restore(user: &User, procurement: &Procurement) -> laravel::Result<bool> {
        Self::archive(user, procurement).await
    }

    pub async fn correct(user: &User, procurement: &Procurement) -> laravel::Result<bool> {
        if !user.check_permission_to("edit procurement").await? {
            return Ok(false);
        }
        if user.has_role("bac_secretariat").await? {
            return Ok(owns(user, procurement));
        }
        Ok(true)
    }
}

fn owns(user: &User, procurement: &Procurement) -> bool {
    procurement.user_id.as_deref() == Some(&user.id.to_string())
}
