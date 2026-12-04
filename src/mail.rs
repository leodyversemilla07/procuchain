mod account_locked_email;
mod account_unlocked_email;
mod integrity_breach_email;
mod integrity_digest_email;

pub use account_locked_email::AccountLockedEmail;
pub use account_unlocked_email::AccountUnlockedEmail;
pub use integrity_breach_email::{EmailFieldDifference, IntegrityBreachEmail};
pub use integrity_digest_email::{DigestViolation, IntegrityDigestEmail};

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
