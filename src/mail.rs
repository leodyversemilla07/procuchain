mod account_locked_email;
mod account_unlocked_email;
mod audit_event_email;
mod blockchain_job_failed_email;
mod integrity_breach_email;
mod integrity_digest_email;
mod new_location_login_alert_email;
mod procurement_correction_submitted_email;
mod procurement_stage_updated_email;

pub use account_locked_email::AccountLockedEmail;
pub use account_unlocked_email::AccountUnlockedEmail;
pub use audit_event_email::AuditEventEmail;
pub use blockchain_job_failed_email::BlockchainJobFailedEmail;
pub use integrity_breach_email::{EmailFieldDifference, IntegrityBreachEmail};
pub use integrity_digest_email::{DigestViolation, IntegrityDigestEmail};
pub use new_location_login_alert_email::NewLocationLoginAlertEmail;
pub use procurement_correction_submitted_email::ProcurementCorrectionSubmittedEmail;
pub use procurement_stage_updated_email::ProcurementStageUpdatedEmail;

use laravel::mail::Mailable;
use laravel::prelude::*;

use crate::http::handlers::invitations;

#[derive(Mailable)]
#[mail(subject = "You're invited to join Procuchain")]
pub struct UserInvitationEmail {
    pub name: String,
    pub role_display: String,
    pub invited_by: String,
    pub accept_url: String,
    pub expires_at: String,
}

impl UserInvitationEmail {
    pub fn new(name: String, role: &str, invited_by: String, token: &str) -> laravel::Result<Self> {
        Ok(Self {
            name,
            role_display: role
                .split('_')
                .map(|word| {
                    let mut characters = word.chars();
                    characters
                        .next()
                        .map(|first| first.to_uppercase().chain(characters).collect::<String>())
                        .unwrap_or_default()
                })
                .collect::<Vec<_>>()
                .join(" "),
            invited_by,
            accept_url: route!(invitations::show, token)?,
            expires_at: laravel::now().plus(7.days()).format("%B %-d, %Y at %-I:%M %p"),
        })
    }
}
