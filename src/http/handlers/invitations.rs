use laravel::auth::Auth;
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::json;

use crate::models::{User, UserInvitation};
use crate::services::{audit_logs, multichain::MultiChain};

#[laravel::input]
#[validate(anyone)]
pub struct AcceptInvitation {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

pub async fn show(Params(token): Params<String>) -> laravel::Result<Response> {
    let invitation = UserInvitation::query()
        .filter(UserInvitation::token.eq(&token))
        .first_or_fail()
        .await?;

    if !invitation.is_valid() {
        let status = if invitation.expires_at.is_past() {
            "This invitation has expired."
        } else if invitation.accepted_at.is_some() {
            "This invitation has already been accepted."
        } else {
            "This invitation is no longer valid."
        };

        return Ok(Redirect::to("/login").with("status", status).into_response());
    }

    let inviter = User::query()
        .filter(User::id.eq(invitation.invited_by))
        .first_or_fail()
        .await?;
    let invitation_data = json!({
        "email": invitation.email,
        "name": invitation.name,
        "role": invitation.role,
        "role_display": display_role(&invitation.role),
        "invited_by": inviter.name,
        "expires_at": invitation.expires_at.format("%B %-d, %Y at %-I:%M %p"),
        "expires_at_human": invitation.expires_at.for_humans(),
    });

    Ok(inertia::render(
        "auth/accept-invitation",
        props! {
            invitation => invitation_data,
            token,
        },
    )
    .into_response())
}

pub async fn accept(
    auth: Auth<User>,
    multichain: Inject<MultiChain>,
    Params(token): Params<String>,
    Valid(form): Valid<AcceptInvitation>,
) -> laravel::Result<Redirect> {
    let mut invitation = UserInvitation::query()
        .filter(UserInvitation::token.eq(&token))
        .first_or_fail()
        .await?;

    if !invitation.is_valid() {
        let status = if invitation.expires_at.is_past() {
            "This invitation has expired."
        } else if invitation.accepted_at.is_some() {
            "This invitation has already been accepted."
        } else {
            "This invitation is no longer valid."
        };

        return Ok(Redirect::to("/login").with("status", status));
    }

    let user = db::transaction(async |_| {
        let address = multichain.new_address().await?;
        let user = create!(User {
            name: &form.name,
            email: &invitation.email,
            role: Some(invitation.role.clone()),
            blockchain_address: Some(address),
            email_verified_at: laravel::now(),
            password: &form.password,
        })
        .await?;

        update!(invitation {
            accepted_at: laravel::now(),
            user_id: Some(user.id),
        })
        .await?;

        Ok(user)
    })
    .await?;

    auth.login(&user).await?;
    let mut audit_context =
        laravel::context::get_hidden::<audit_logs::AuditContext>("audit_context").unwrap_or_default();
    audit_context.user_id = Some(user.id);
    audit_context.actor_name = Some(user.name.clone());
    audit_context.blockchain_address = user.blockchain_address.clone();
    laravel::context::add_hidden("audit_context", audit_context);
    audit_logs::record(
        "auth.invitation_accepted",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        Some(json!({"email": user.email, "role": user.role})),
    )
    .await;

    Ok(Redirect::to(user.dashboard_path().await?).with(
        "status",
        "Welcome to Procuchain! Your account has been created successfully.",
    ))
}

fn display_role(role: &str) -> String {
    role.split('_')
        .map(|word| {
            let mut characters = word.chars();
            characters
                .next()
                .map(|first| first.to_uppercase().chain(characters).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}
