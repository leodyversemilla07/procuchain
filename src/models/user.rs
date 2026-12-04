use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken, policy};
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::notification::{Receives, ReceivesMail};
use laravel::time::Timestamp;

use crate::notifications::web_push::WebPush;

#[model]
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
    pub fn dashboard_path(&self) -> &'static str {
        match self.role.as_deref() {
            Some("bac_secretariat") => "/bac-secretariat/dashboard",
            Some("bac_chairman") => "/bac-chairman/dashboard",
            Some("hope") => "/hope/dashboard",
            Some("admin") => "/admin/dashboard",
            _ => "/",
        }
    }

    pub fn is_currently_locked(&self) -> bool {
        self.account_locked
            && self
                .lock_expires_at
                .is_none_or(|expires_at| expires_at > laravel::now().into())
    }

    pub fn has_enabled_two_factor(&self) -> bool {
        self.two_factor_confirmed_at.is_some() && self.two_factor_secret.is_some()
    }

    pub fn can_manage_procurement(&self) -> bool {
        matches!(self.role.as_deref(), Some("admin" | "bac_secretariat"))
    }

    pub fn can_approve_procurement(&self) -> bool {
        matches!(self.role.as_deref(), Some("admin" | "bac_chairman" | "hope"))
    }

    pub fn can_manage_documents(&self) -> bool {
        matches!(self.role.as_deref(), Some("admin" | "bac_secretariat"))
    }

    pub fn can_view_documents(&self) -> bool {
        matches!(
            self.role.as_deref(),
            Some("admin" | "bac_secretariat" | "bac_chairman" | "hope")
        )
    }

    pub fn can_manage_stages(&self) -> bool {
        matches!(self.role.as_deref(), Some("admin" | "bac_secretariat"))
    }

    pub fn can_access_blockchain(&self) -> bool {
        matches!(
            self.role.as_deref(),
            Some("admin" | "bac_secretariat" | "bac_chairman" | "hope")
        )
    }

    pub fn can_manage_users(&self) -> bool {
        self.role.as_deref() == Some("admin")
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
    pub fn manage_workflow_config(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }

    pub fn manage_stage_document_config(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }
}

pub struct UserManagementPolicy;

#[policy]
impl UserManagementPolicy {
    pub fn manage(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }
}

pub struct AccountLockPolicy;

#[policy]
impl AccountLockPolicy {
    pub fn manage(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }
}

pub struct LoginLogPolicy;

#[policy]
impl LoginLogPolicy {
    pub fn view(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }
}

pub struct BlockedIpPolicy;

#[policy]
impl BlockedIpPolicy {
    pub fn manage(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }
}

pub struct BlockchainExplorerPolicy;

#[policy]
impl BlockchainExplorerPolicy {
    pub fn view(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }

    pub fn view_transactions(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }
}

pub struct BlockchainSyncPolicy;

#[policy]
impl BlockchainSyncPolicy {
    pub fn manage(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }
}

pub struct BlockchainNetworkPolicy;

#[policy]
impl BlockchainNetworkPolicy {
    pub fn view(user: &User) -> bool {
        user.role.as_deref() == Some("admin")
    }
}

pub struct SharedLedgerPolicy;

#[policy]
impl SharedLedgerPolicy {
    pub fn view(user: &User) -> bool {
        matches!(
            user.role.as_deref(),
            Some("admin" | "bac_secretariat" | "bac_chairman" | "hope")
        )
    }
}

pub struct ReportsPolicy;

#[policy]
impl ReportsPolicy {
    pub fn view(user: &User) -> bool {
        matches!(
            user.role.as_deref(),
            Some("admin" | "bac_secretariat" | "bac_chairman" | "hope")
        )
    }

    pub fn generate(user: &User) -> bool {
        matches!(user.role.as_deref(), Some("admin" | "bac_secretariat"))
    }

    pub fn export(user: &User) -> bool {
        Self::view(user)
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
