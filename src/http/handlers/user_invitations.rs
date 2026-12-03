use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::mail;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::json;

use crate::mail::UserInvitationEmail;
use crate::models::{User, UserInvitation, UserInvitationPolicy};
use crate::services::audit_logs;

#[laravel::input]
#[validate(authenticated)]
pub struct SendInvitation {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required)]
    role: String,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    user.authorize(UserInvitationPolicy::manage, ()).await?;

    let invitations = UserInvitation::query()
        .order_by(UserInvitation::created_at.desc())
        .get()
        .await?;
    let users = User::query().get().await?;
    let users_by_id: HashMap<_, _> = users.iter().map(|user| (user.id, user)).collect();

    let invitation_data: Vec<_> = invitations
        .iter()
        .map(|invitation| {
            let invited_by = users_by_id.get(&invitation.invited_by);
            let revoked_by = invitation.revoked_by.and_then(|id| users_by_id.get(&id));
            let accepted_user = invitation.user_id.and_then(|id| users_by_id.get(&id));
            json!({
                "id": invitation.id,
                "email": invitation.email,
                "name": invitation.name,
                "role": invitation.role,
                "role_display": display_role(&invitation.role),
                "invited_by": invited_by.map(|person| person_summary(person)),
                "expires_at": invitation.expires_at.format("%Y-%m-%d %H:%M:%S"),
                "expires_at_human": invitation.expires_at.for_humans(),
                "accepted_at": invitation.accepted_at.map(|date| date.format("%Y-%m-%d %H:%M:%S")),
                "revoked": invitation.revoked,
                "revoked_at": invitation.revoked_at.map(|date| date.format("%Y-%m-%d %H:%M:%S")),
                "revoked_by": revoked_by.map(|person| person_summary(person)),
                "user": accepted_user.map(|person| person_summary(person)),
                "status": invitation.status(),
                "is_valid": invitation.is_valid(),
                "is_pending": invitation.is_valid(),
                "created_at": invitation.created_at.format("%Y-%m-%d %H:%M:%S"),
            })
        })
        .collect();

    Ok(inertia::render(
        "admin/user-invitations",
        props! {
            invitations => invitation_data,
            roles => ["bac_secretariat", "bac_chairman", "hope"],
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SendInvitation>,
) -> laravel::Result<Redirect> {
    user.authorize(UserInvitationPolicy::manage, ()).await?;
    if !matches!(form.role.as_str(), "bac_secretariat" | "bac_chairman" | "hope") {
        laravel::validation::invalid!(role => "Select a valid role for the invitee.");
    }

    if UserInvitation::query()
        .filter(UserInvitation::email.eq(&form.email))
        .first()
        .await?
        .is_some()
    {
        laravel::validation::invalid!(email => "An invitation already exists for this email address.");
    }

    let invitation = create!(UserInvitation {
        email: &form.email,
        name: &form.name,
        role: &form.role,
        token: laravel::str::random(64),
        invited_by: user.id,
        expires_at: laravel::now().plus(7.days()),
        accepted_at: None,
        user_id: None,
        revoked: false,
        revoked_at: None,
        revoked_by: None,
        ..
    })
    .await?;

    send_invitation(&invitation, &user).await?;
    audit_logs::record(
        "admin.invitation_sent",
        Some("invitation"),
        Some(&invitation.id.to_string()),
        None,
        Some(json!({"email": invitation.email, "role": invitation.role})),
    )
    .await;

    Ok(Redirect::back().with("success", format!("Invitation sent to {}.", invitation.email)))
}

pub async fn resend(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    user.authorize(UserInvitationPolicy::manage, ()).await?;
    let mut invitation = UserInvitation::query().find_or_fail(id).await?;
    if !invitation.is_valid() {
        return Ok(Redirect::back().with("error", "This invitation cannot be resent."));
    }

    invitation.expires_at = laravel::now().plus(7.days()).into();
    update!(invitation {
        expires_at: invitation.expires_at
    })
    .await?;
    send_invitation(&invitation, &user).await?;
    audit_logs::record(
        "admin.invitation_resent",
        Some("invitation"),
        Some(&invitation.id.to_string()),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with("success", format!("Invitation resent to {}.", invitation.email)))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    user.authorize(UserInvitationPolicy::manage, ()).await?;
    let mut invitation = UserInvitation::query().find_or_fail(id).await?;
    if invitation.accepted_at.is_some() || invitation.revoked {
        return Ok(Redirect::back().with("error", "This invitation can no longer be revoked."));
    }

    update!(invitation {
        revoked: true,
        revoked_at: laravel::now(),
        revoked_by: Some(user.id),
    })
    .await?;
    audit_logs::record(
        "admin.invitation_revoked",
        Some("invitation"),
        Some(&invitation.id.to_string()),
        None,
        None,
    )
    .await;

    Ok(Redirect::back().with("success", "Invitation revoked successfully."))
}

async fn send_invitation(invitation: &UserInvitation, inviter: &User) -> laravel::Result<()> {
    let email = UserInvitationEmail::new(
        invitation.name.clone(),
        &invitation.role,
        inviter.name.clone(),
        &invitation.token,
    )?;
    mail::to(&invitation.email).queue(email).await?;
    Ok(())
}

fn person_summary(user: &User) -> serde_json::Value {
    json!({"id": user.id, "name": user.name, "email": user.email})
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
