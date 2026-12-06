use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::User;
use crate::services::{audit_logs, login_logs, two_factor};

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactor {
    #[validate(required, min_length(6), max_length(6))]
    code: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct VerifyChallenge {
    #[validate(max_length(6))]
    code: Option<String>,
    #[validate(max_length(32))]
    recovery_code: Option<String>,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "settings/two-factor",
        props! {
            "twoFactorEnabled" => user.has_enabled_two_factor(),
            "requiresConfirmation" => true,
        },
    )
}

pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if user.has_enabled_two_factor() {
        return Ok(Redirect::back().with("status", "Two-factor authentication is already enabled."));
    }

    let secret = two_factor::generate_secret();
    let recovery_codes = two_factor::generate_recovery_codes();
    update!(user {
        two_factor_secret: Some(secret),
        two_factor_recovery_codes: Some(recovery_codes),
        two_factor_confirmed_at: None,
    })
    .await?;
    audit_logs::record(
        "settings.two_factor_enabled",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with(
        "status",
        "Scan the QR code and confirm a code to enable two-factor authentication.",
    ))
}

pub async fn qr_code(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let secret = user
        .two_factor_secret
        .as_ref()
        .filter(|_| user.two_factor_confirmed_at.is_none())
        .ok_or_else(|| laravel::abort(404))?;
    let uri = two_factor::provisioning_uri(&user, secret.as_str());
    Ok(Json(json!({"svg": two_factor::qr_svg(&uri)?}))
        .into_response()
        .with_header("cache-control", "no-store"))
}

pub async fn secret_key(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    let secret = user
        .two_factor_secret
        .as_ref()
        .filter(|_| user.two_factor_confirmed_at.is_none())
        .ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({"secretKey": secret.as_str()}))
        .into_response()
        .with_header("cache-control", "no-store"))
}

pub async fn confirm(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<ConfirmTwoFactor>,
) -> laravel::Result<Redirect> {
    let secret = user
        .two_factor_secret
        .as_ref()
        .filter(|_| user.two_factor_confirmed_at.is_none())
        .ok_or_else(|| laravel::abort(409))?;
    if !two_factor::verify_code(secret.as_str(), &form.code) {
        laravel::validation::invalid!(code => "The authentication code is invalid.");
    }

    update!(user {
        two_factor_confirmed_at: Some(laravel::now())
    })
    .await?;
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

pub async fn destroy(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    let was_enabled = user.has_enabled_two_factor();
    if user.two_factor_secret.is_some() || user.two_factor_recovery_codes.is_some() {
        update!(user {
            two_factor_secret: None,
            two_factor_recovery_codes: None,
            two_factor_confirmed_at: None,
        })
        .await?;
    }
    if was_enabled {
        audit_logs::record(
            "settings.two_factor_disabled",
            Some("user"),
            Some(&user.id.to_string()),
            None,
            None,
        )
        .await;
    }

    Ok(Redirect::back().with("status", "Two-factor authentication disabled."))
}

pub async fn recovery_codes(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if !user.has_enabled_two_factor() {
        return Err(laravel::abort(404));
    }
    let codes: Vec<String> = user
        .two_factor_recovery_codes
        .as_ref()
        .map(|codes| codes.iter().cloned().collect())
        .unwrap_or_default();
    Ok(Json(codes).into_response().with_header("cache-control", "no-store"))
}

pub async fn regenerate_recovery_codes(Authenticated(mut user): Authenticated<User>) -> laravel::Result<Redirect> {
    if !user.has_enabled_two_factor() {
        return Err(laravel::abort(404));
    }
    update!(user {
        two_factor_recovery_codes: Some(two_factor::generate_recovery_codes()),
    })
    .await?;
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

pub async fn challenge_page(session: Session) -> laravel::Result<Response> {
    if session.get::<i64>("login.id").is_none() {
        return Ok(Redirect::to("/login").into_response());
    }
    Ok(inertia::render("auth/two-factor-challenge", ()).into_response())
}

pub async fn verify_challenge(
    auth: laravel::auth::Auth<User>,
    session: Session,
    form: ValidRequest<VerifyChallenge>,
) -> laravel::Result<Redirect> {
    let user_id = session.get::<i64>("login.id").or_abort(403)?;
    let remember = session.get::<bool>("login.remember").unwrap_or(false);
    let mut user = User::find_or_fail(user_id).await?;

    if user.is_currently_locked() {
        session.forget("login.id");
        session.forget("login.remember");
        return Ok(Redirect::to("/login").with("error", "This account is temporarily locked."));
    }
    if !user.has_enabled_two_factor() {
        session.forget("login.id");
        session.forget("login.remember");
        return Ok(Redirect::to("/login"));
    }

    let code = form.code.as_deref().filter(|value| !value.is_empty());
    let recovery_code = form.recovery_code.as_deref().filter(|value| !value.is_empty());
    match (code, recovery_code) {
        (Some(code), None) => {
            let secret = user.two_factor_secret.as_ref().or_abort(403)?;
            if !two_factor::verify_code(secret.as_str(), code) {
                laravel::validation::invalid!(code => "The authentication code is invalid.");
            }
        }
        (None, Some(recovery_code)) => {
            let mut codes: Vec<String> = user
                .two_factor_recovery_codes
                .as_ref()
                .map(|codes| codes.iter().cloned().collect())
                .unwrap_or_default();
            let Some(index) = two_factor::recovery_code_index(&codes, recovery_code) else {
                laravel::validation::invalid!(recovery_code => "The recovery code is invalid or has already been used.");
            };
            codes.remove(index);
            update!(user {
                two_factor_recovery_codes: Some(codes)
            })
            .await?;
        }
        _ => laravel::validation::invalid!(code => "Enter an authentication code or a recovery code."),
    }

    session.forget("login.id");
    session.forget("login.remember");
    auth.login(&user).remember(remember).await?;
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
