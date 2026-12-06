use laravel::auth::{Auth, Passwords, RedirectIfAuthenticated};
use laravel::hash::Password;
use laravel::http::middleware::Throttle;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;
use serde_json::json;

use crate::models::User;
use crate::services::{account_lockout_notifications, audit_logs, login_logs};

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[validate(required, email)]
    email: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPassword {
    #[validate(required, current_password)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("auth/login", props! { canResetPassword => true })
}

pub async fn login(auth: Auth<User>, session: Session, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", form.email.to_lowercase(), form.request().ip());

    rate_limit::check(&key, limit).await??;

    if login_logs::is_ip_blocked(&form.request().ip().to_string()).await? {
        return Err(laravel::abort_with(
            403,
            "Your IP address has been blocked. Please contact the administrator if you believe this is an error.",
        ));
    }

    let mut account = User::query().filter(User::email.eq(&form.email)).first().await?;

    if let Some(user) = account.as_mut()
        && user.account_locked
    {
        let lock_expired = user
            .lock_expires_at
            .is_some_and(|expires_at| expires_at <= laravel::now().into());

        if lock_expired {
            update!(user {
                account_locked: false,
                locked_at: None,
                lock_expires_at: None,
                failed_login_attempts: 0,
                last_failed_login_at: None,
                locked_reason: None,
            })
            .await?;
            account_lockout_notifications::send_unlocked(user, "Automatic expiration", true, "system").await;
            audit_logs::record(
                "account.unlocked",
                Some("user"),
                Some(&user.id.to_string()),
                None,
                Some(json!({"email": user.email, "reason": "Automatic expiration"})),
            )
            .await;
        } else {
            laravel::validation::invalid!(email => "This account is temporarily locked. Try again after the lock period expires.");
        }
    }

    let user = match auth.validate(&form.email, &form.password).await? {
        Some(user) => user,
        None => {
            rate_limit::hit(&key, limit).await?;

            if let Some(account) = account {
                update!(User::query().filter(User::id.eq(account.id)) {
                    failed_login_attempts += 1,
                    last_failed_login_at: Some(laravel::now()),
                })
                .await?;

                let mut account = User::find_or_fail(account.id).await?;
                if account.failed_login_attempts >= 3 {
                    update!(account {
                        account_locked: true,
                        locked_at: Some(laravel::now()),
                        lock_expires_at: Some(laravel::now().plus(30.minutes())),
                        locked_reason: Some("Account locked due to multiple failed login attempts".to_owned()),
                    })
                    .await?;
                    account = User::find_or_fail(account.id).await?;
                    account_lockout_notifications::send_locked(
                        &account,
                        "Account locked due to multiple failed login attempts",
                        "30 minutes",
                    )
                    .await;
                    audit_logs::record(
                        "account.locked",
                        Some("user"),
                        Some(&account.id.to_string()),
                        None,
                        Some(json!({"email": account.email, "reason": account.locked_reason})),
                    )
                    .await;
                }
            }

            if let Err(error) = login_logs::log_failure(Some(&form.email), form.request()).await {
                tracing::error!(%error, "Failed to record a failed login attempt");
            }

            laravel::validation::invalid!(email => "These credentials do not match our records.");
        }
    };

    rate_limit::clear(&key).await?;

    if user.has_enabled_two_factor() {
        session.put("login.id", user.id);
        session.put("login.remember", form.remember);
        return Ok(Redirect::to("/two-factor-challenge"));
    }

    auth.login(&user).remember(form.remember).await?;

    if user.failed_login_attempts > 0 {
        update!(User::query().filter(User::id.eq(user.id)) {
            failed_login_attempts: 0,
            last_failed_login_at: None,
        })
        .await?;
    }

    if let Err(error) = login_logs::log_success(user.id, form.request()).await {
        tracing::error!(%error, "Failed to record a successful login");
    }
    laravel::context::add_hidden(
        "audit_context",
        audit_logs::AuditContext {
            user_id: Some(user.id),
            ip_address: Some(form.request().ip().to_string()),
            user_agent: form.request().header("user-agent").map(str::to_owned),
            actor_name: Some(user.name.clone()),
            blockchain_address: user.blockchain_address.clone(),
        },
    );
    audit_logs::record("auth.login", Some("user"), Some(&user.id.to_string()), None, None).await;

    Ok(Redirect::to(user.dashboard_path().await?))
}

pub async fn logout(auth: Auth<User>, inertia: inertia::Inertia) -> laravel::Result<Redirect> {
    if let Some(user) = auth.user().await? {
        if let Err(error) = login_logs::log_logout(user.id).await {
            tracing::error!(%error, "Failed to record a logout");
        }
        audit_logs::record("auth.logout", Some("user"), Some(&user.id.to_string()), None, None).await;
    }

    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}

pub async fn show_forgot_password() -> Page {
    inertia::render("auth/forgot-password", props! {})
}

pub async fn send_reset_link(
    passwords: Passwords<User>,
    Valid(form): Valid<ForgotPassword>,
) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}

#[laravel::auth::page(reset_password)]
pub async fn show_reset_password(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("auth/reset-password", props! { "token" => token, "email" => email })
}

pub async fn reset_password(
    passwords: Passwords<User>,
    Valid(form): Valid<ResetPassword>,
) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;
    if let Some(user) = User::query().filter(User::email.eq(&form.email)).first().await? {
        let mut audit_context =
            laravel::context::get_hidden::<audit_logs::AuditContext>("audit_context").unwrap_or_default();
        audit_context.user_id = Some(user.id);
        audit_context.actor_name = Some(user.name.clone());
        audit_context.blockchain_address = user.blockchain_address.clone();
        laravel::context::add_hidden("audit_context", audit_context);
        audit_logs::record(
            "auth.password_reset",
            Some("user"),
            Some(&user.id.to_string()),
            None,
            None,
        )
        .await;
    }

    Ok(Redirect::to("/login").with("status", "Your password has been reset."))
}

pub async fn show_confirm_password() -> Page {
    inertia::render("auth/confirm-password", ())
}

pub async fn confirm_password(session: Session, Valid(_form): Valid<ConfirmPassword>) -> laravel::Result<Redirect> {
    let confirmed_at = laravel::now().format("%s").parse::<i64>().unwrap_or_default();
    session.put("auth.password_confirmed_at", confirmed_at);

    Ok(Redirect::intended(crate::http::handlers::dashboard::show, ()))
}

pub fn guest_routes(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", show_login);
        route.post("/login", login);
        route.get("/forgot-password", show_forgot_password);
        route
            .post("/forgot-password", send_reset_link)
            .middleware(Throttle::per_minute(6).bucket("password-reset-link"));
        route.get("/reset-password/{token}", show_reset_password);
        route
            .post("/reset-password", reset_password)
            .middleware(Throttle::per_minute(6).bucket("password-reset"));
    });
}
