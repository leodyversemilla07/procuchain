use laravel::auth::policy;
use laravel::model::model;
use laravel::time::{Dates, Timestamp};
use spatie_permission::HasRoles;

use crate::models::User;

#[model]
pub struct UserInvitation {
    pub id: i64,
    pub email: String,
    pub name: String,
    pub role: String,
    pub token: String,
    pub invited_by: i64,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub user_id: Option<i64>,
    #[default]
    pub revoked: bool,
    pub revoked_at: Option<Timestamp>,
    pub revoked_by: Option<i64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl UserInvitation {
    pub fn is_valid(&self) -> bool {
        !self.expires_at.is_past() && self.accepted_at.is_none() && !self.revoked
    }

    pub fn status(&self) -> &'static str {
        if self.accepted_at.is_some() {
            "accepted"
        } else if self.revoked {
            "revoked"
        } else if self.expires_at.is_past() {
            "expired"
        } else {
            "pending"
        }
    }
}

pub struct UserInvitationPolicy;

#[policy]
impl UserInvitationPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("create users").await
    }
}
