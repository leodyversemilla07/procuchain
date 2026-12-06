use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::notification::{Receives, ReceivesMail};
use laravel::time::{Dates, Timestamp};
use spatie_permission::HasRoles;

use crate::notifications::web_push::WebPush;

#[model(morph = "App\\Models\\User")]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: Option<String>,
    pub blockchain_address: Option<String>,
    #[default]
    pub email_notifications_enabled: bool,
    pub notification_preferences: Option<serde_json::Value>,
    pub email_verified_at: Option<Timestamp>,
    #[default]
    pub account_locked: bool,
    pub locked_at: Option<Timestamp>,
    pub lock_expires_at: Option<Timestamp>,
    #[default]
    pub failed_login_attempts: i32,
    pub last_failed_login_at: Option<Timestamp>,
    pub locked_reason: Option<String>,
    #[serde(skip)]
    pub two_factor_secret: Option<Encrypted<String>>,
    #[serde(skip)]
    pub two_factor_recovery_codes: Option<Encrypted<Vec<String>>>,
    pub two_factor_confirmed_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub async fn has_role_name(&self, role: &str) -> laravel::Result<bool> {
        Ok(self.has_role(role).await? || self.role.as_deref() == Some(role))
    }

    pub async fn dashboard_path(&self) -> laravel::Result<&'static str> {
        let roles = self.get_role_names().await?;
        let role = roles.first().map(String::as_str).or(self.role.as_deref());
        Ok(match role {
            Some("bac_secretariat") => "/bac-secretariat/dashboard",
            Some("bac_chairman") => "/bac-chairman/dashboard",
            Some("hope") => "/hope/dashboard",
            Some("admin") => "/admin/dashboard",
            _ => "/",
        })
    }

    pub fn is_currently_locked(&self) -> bool {
        self.account_locked
            && self
                .lock_expires_at
                .is_none_or(|expires_at| expires_at > laravel::now().into())
    }

    /// The minutes left before the lock expires.
    pub fn remaining_lock_minutes(&self) -> i64 {
        if !self.account_locked {
            return 0;
        }
        let Some(expires_at) = self.lock_expires_at else {
            return 0;
        };

        laravel::now().timestamp().diff_in_minutes(&expires_at).max(0)
    }

    /// The remaining lock time in a human readable form.
    pub fn lock_time_remaining(&self) -> Option<String> {
        let minutes = self.remaining_lock_minutes();
        if minutes == 0 {
            return None;
        }

        if minutes < 60 {
            return Some(format!("{minutes} minute{}", if minutes == 1 { "" } else { "s" }));
        }

        let hours = minutes / 60;
        let rest = minutes % 60;
        let mut remaining = format!("{hours} hour{}", if hours == 1 { "" } else { "s" });
        if rest > 0 {
            remaining.push_str(&format!(" {rest} minute{}", if rest == 1 { "" } else { "s" }));
        }

        Some(remaining)
    }

    pub fn has_enabled_two_factor(&self) -> bool {
        self.two_factor_confirmed_at.is_some() && self.two_factor_secret.is_some()
    }

    pub async fn can_manage_procurement(&self) -> laravel::Result<bool> {
        self.has_any_permission(["create procurement", "edit procurement", "delete procurement"])
            .await
    }

    pub async fn can_approve_procurement(&self) -> laravel::Result<bool> {
        self.check_permission_to("approve procurement").await
    }

    pub async fn can_manage_documents(&self) -> laravel::Result<bool> {
        self.has_any_permission(["upload documents", "delete documents"]).await
    }

    pub async fn can_view_documents(&self) -> laravel::Result<bool> {
        self.check_permission_to("view documents").await
    }

    pub async fn can_manage_stages(&self) -> laravel::Result<bool> {
        self.has_any_permission([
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
        .await
    }

    pub async fn can_access_blockchain(&self) -> laravel::Result<bool> {
        self.has_any_permission(["view blockchain transactions", "publish to blockchain"])
            .await
    }

    pub async fn can_manage_users(&self) -> laravel::Result<bool> {
        self.has_any_permission([
            "manage users",
            "create users",
            "edit users",
            "delete users",
            "assign roles",
        ])
        .await
    }
}

impl ReceivesMail for User {
    fn mail_address(&self) -> Option<Address> {
        Some(Address::new(&self.email).with_name(&self.name))
    }
}

impl Receives<WebPush> for User {
    fn route(&self) -> Option<i64> {
        Some(self.id)
    }
}

pub struct SettingsPolicy;

#[policy]
impl SettingsPolicy {
    pub async fn manage_workflow_config(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage settings").await
    }

    pub async fn manage_stage_document_config(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage settings").await
    }
}

pub struct UserManagementPolicy;

#[policy]
impl UserManagementPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage users").await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("create users").await
    }

    pub async fn update(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("edit users").await
    }

    pub async fn delete(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("delete users").await
    }
}

pub struct AccountLockPolicy;

#[policy]
impl AccountLockPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage users").await
    }
}

pub struct LoginLogPolicy;

#[policy]
impl LoginLogPolicy {
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage users").await
    }
}

pub struct BlockedIpPolicy;

#[policy]
impl BlockedIpPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage users").await
    }
}

pub struct BlockchainExplorerPolicy;

#[policy]
impl BlockchainExplorerPolicy {
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("view blockchain transactions").await
    }

    pub async fn view_transactions(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("view blockchain transactions").await
    }

    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.has_role("admin").await
    }
}

pub struct BlockchainSyncPolicy;

#[policy]
impl BlockchainSyncPolicy {
    pub async fn manage(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("publish to blockchain").await
    }
}

pub struct BlockchainNetworkPolicy;

#[policy]
impl BlockchainNetworkPolicy {
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("view blockchain transactions").await
    }
}

pub struct SharedLedgerPolicy;

#[policy]
impl SharedLedgerPolicy {
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("view blockchain transactions").await
    }
}

pub struct ReportsPolicy;

#[policy]
impl ReportsPolicy {
    pub async fn view(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("view procurement").await
    }

    pub async fn generate(user: &User) -> laravel::Result<bool> {
        user.check_permission_to("manage procurements").await
    }

    pub async fn export(user: &User) -> laravel::Result<bool> {
        user.has_any_permission(["manage procurements", "download documents"])
            .await
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
