use laravel::auth::{Authenticated, TwoFactor};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Valid, ValidRequest};
use serde_json::json;

use crate::models::User;
use crate::services::{audit_logs, login_logs};

pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "settings/two-factor",
        props! {
            "twoFactorEnabled" => user.has_two_factor(),
            "requiresConfirmation" => true,
        },
    )
}

pub async fn store(Authenticated(user): Authenticated<User>, two_factor: TwoFactor<User>) -> laravel::Result<Redirect> {
    if user.has_two_factor() {
        return Ok(Redirect::back().with("status", "Two-factor authentication is already enabled."));
    }

    two_factor.enable().await?;

    Ok(Redirect::back().with(
        "status",
        "Scan the QR code and confirm a code to enable two-factor authentication.",
    ))
}

pub async fn qr_code(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
) -> laravel::Result<Response> {
    if user.has_two_factor() {
        return Err(laravel::abort(404));
    }

    let setup = two_factor.pending()?.ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({"svg": setup.qr_code_svg()?}))
        .into_response()
        .with_header("cache-control", "no-store"))
}

pub async fn secret_key(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
) -> laravel::Result<Response> {
    if user.has_two_factor() {
        return Err(laravel::abort(404));
    }

    let setup = two_factor.pending()?.ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({"secretKey": setup.secret()}))
        .into_response()
        .with_header("cache-control", "no-store"))
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required)]
    code: Password,
}

pub async fn confirm(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
    Valid(form): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    two_factor.confirm(&form.code).await?;

    audit_logs::record(
        "settings.two_factor_enabled",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        None,
    )
    .await;
    audit_logs::record(
        "settings.two_factor_confirmed",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with("status", "Two-factor authentication confirmed."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
) -> laravel::Result<Redirect> {
    if !user.has_two_factor() {
        return Ok(Redirect::back().with("status", "Two-factor authentication is already disabled."));
    }

    two_factor.disable().await?;
    audit_logs::record(
        "settings.two_factor_disabled",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with("status", "Two-factor authentication disabled."))
}

pub async fn recovery_codes(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let credentials = user.two_factor.as_ref().ok_or_else(|| laravel::abort(404))?;
    Ok(Json(credentials.recovery_codes().to_vec())
        .into_response()
        .with_header("cache-control", "no-store"))
}

pub async fn regenerate_recovery_codes(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
) -> laravel::Result<Redirect> {
    if !user.has_two_factor() {
        return Err(laravel::abort(404));
    }

    two_factor.regenerate_recovery_codes().await?;
    audit_logs::record(
        "settings.two_factor_recovery_codes_regenerated",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with("status", "Recovery codes regenerated."))
}

#[laravel::auth::page(two_factor_challenge)]
pub async fn challenge_page(two_factor: TwoFactor<User>) -> laravel::Result<Response> {
    if two_factor.challenged_user().await?.is_none() {
        return Ok(redirect!(crate::http::handlers::auth::show_login).into_response());
    }

    Ok(inertia::render("auth/two-factor-challenge", ()).into_response())
}

#[laravel::input]
#[validate(anyone)]
pub struct Challenge {
    #[validate(required)]
    code: Password,
}

pub async fn challenge(two_factor: TwoFactor<User>, form: ValidRequest<Challenge>) -> laravel::Result<Redirect> {
    let challenged_user = two_factor.challenged_user().await?.or_abort(401)?;
    if challenged_user.is_currently_locked() {
        return Err(laravel::abort_with(403, "This account is temporarily locked."));
    }

    let user = two_factor.challenge(&form.code).await?;
    if user.failed_login_attempts > 0 {
        update!(User::query().filter(User::id.eq(user.id)) {
            failed_login_attempts: 0,
            last_failed_login_at: None,
        })
        .await?;
    }

    if let Err(error) = login_logs::log_success(user.id, form.request()).await {
        tracing::error!(%error, "Failed to record a successful two-factor login");
    }

    let request = form.request();
    laravel::context::add_hidden(
        "audit_context",
        audit_logs::AuditContext {
            user_id: Some(user.id),
            ip_address: Some(request.ip().to_string()),
            user_agent: request.header("user-agent").map(str::to_owned),
            actor_name: Some(user.name.clone()),
            blockchain_address: user.blockchain_address.clone(),
        },
    );
    audit_logs::record("auth.login", Some("user"), Some(&user.id.to_string()), None, None).await;

    Ok(Redirect::to(user.dashboard_path().await?))
}
