use laravel::auth::{EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn notice(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if user.has_verified_email() {
        return Ok(Redirect::to(user.dashboard_path().await?).into_response());
    }

    Ok(inertia::render("auth/verify-email", props! { "email" => user.email }).into_response())
}

pub async fn resend(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::to(user.dashboard_path().await?));
    }

    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "verification-link-sent"))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    let user = match verification.verify().await {
        Ok(user) => user,
        Err(error) if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() => {
            return Ok(Redirect::to("/email/verify").with(
                "status",
                "That verification link has expired or is invalid. Request a new one to continue.",
            ));
        }
        Err(error) => return Err(error),
    };

    Ok(Redirect::to(user.dashboard_path().await?).with("status", "Your email is verified."))
}
