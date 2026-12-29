use laravel::auth::{Authenticated, Passwords};
use laravel::db;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Valid;
use serde_json::json;
use spatie_permission::HasRoles;

use crate::jobs::publish_user_registration::PublishUserRegistration;
use crate::models::{User, UserManagementPolicy};
use crate::services::{audit_logs, multichain::MultiChain};

const ROLES: [&str; 4] = ["admin", "bac_secretariat", "bac_chairman", "hope"];

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
    #[validate(required)]
    role: String,
    #[validate(max_length(255))]
    blockchain_address: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUser {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
    #[validate(password, confirmed)]
    password: Option<Password>,
    #[validate(required)]
    role: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkDeleteUsers {
    #[validate(required, min_items(1), distinct)]
    user_ids: Vec<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ResetUserPassword {
    #[validate(max_length(500))]
    reason: Option<String>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Page> {
    actor.authorize(UserManagementPolicy::manage, ()).await?;
    let users = User::query().order_by(User::created_at.desc()).get().await?;
    let mut user_data = Vec::new();
    for user in users.iter().filter(|user| user.id != actor.id) {
        let role_names = user.get_role_names().await?;
        let role = user
            .role
            .as_deref()
            .or_else(|| role_names.first().map(String::as_str))
            .unwrap_or_default();
        let roles: Vec<_> = role_names
            .iter()
            .enumerate()
            .map(|(id, name)| json!({"id": id, "name": name}))
            .collect();

        user_data.push(json!({
            "id": user.id,
            "name": user.name,
            "email": user.email,
            "role": role,
            "roles": roles,
            "blockchain_address": user.blockchain_address,
            "email_verified_at": user.email_verified_at.map(|date| date.format("%Y-%m-%d %H:%M:%S")),
            "created_at": user.created_at.format("%Y-%m-%d %H:%M:%S"),
            "updated_at": user.updated_at.format("%Y-%m-%d %H:%M:%S"),
            "two_factor_enabled": user.has_two_factor(),
            "two_factor_enabled_at": user.two_factor.as_ref().map(|credentials| credentials.enabled_at().format("%Y-%m-%d %H:%M:%S")),
        }));
    }

    Ok(inertia::render(
        "admin/user-management",
        props! {
            users => user_data,
            roles => ROLES,
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    multichain: Inject<MultiChain>,
    Valid(form): Valid<StoreUser>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserManagementPolicy::create, ()).await?;
    validate_role(&form.role)?;

    let address = match form.blockchain_address.as_deref().filter(|address| !address.is_empty()) {
        Some(address) if multichain.validate_address(address).await? => address.to_owned(),
        Some(_) => laravel::validation::invalid!(blockchain_address => "Invalid blockchain address provided."),
        None => multichain.new_address().await?,
    };
    let user = create!(User {
        name: &form.name,
        email: &form.email,
        role: Some(form.role),
        blockchain_address: Some(address),
        email_verified_at: None,
        password: &form.password,
    })
    .await?;

    PublishUserRegistration {
        user: user.clone(),
        registered_by: actor.name.clone(),
        previous_address: None,
    }
    .dispatch()
    .await?;
    audit_logs::record(
        "user.created",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        Some(json!({"name": user.name, "email": user.email, "role": user.role})),
    )
    .await;

    tracing::info!(user_id = user.id, actor_id = actor.id, "Admin created a user");
    Ok(Redirect::back().with("status", "User created successfully with blockchain address."))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    Valid(form): Valid<UpdateUser>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserManagementPolicy::update, ()).await?;
    validate_role(&form.role)?;
    let mut user = User::query().find_or_fail(id).await?;
    let old_values = json!({"name": user.name, "email": user.email, "role": user.role});
    ensure_email_available(&form.email, id).await?;
    ensure_admin_remains(&user, &form.role).await?;

    if let Some(password) = form.password.as_ref() {
        update!(user {
            name: &form.name,
            email: &form.email,
            role: Some(form.role),
            password,
        })
        .await?;
    } else {
        update!(user {
            name: &form.name,
            email: &form.email,
            role: Some(form.role),
        })
        .await?;
    }
    audit_logs::record(
        "user.updated",
        Some("user"),
        Some(&user.id.to_string()),
        Some(old_values),
        Some(json!({"name": user.name, "email": user.email, "role": user.role})),
    )
    .await;

    tracing::info!(user_id = user.id, actor_id = actor.id, "Admin updated a user");
    Ok(Redirect::back().with("status", "User updated successfully."))
}

pub async fn destroy(Authenticated(actor): Authenticated<User>, Params(id): Params<i64>) -> laravel::Result<Redirect> {
    actor.authorize(UserManagementPolicy::delete, ()).await?;
    if id == actor.id {
        return Ok(Redirect::back().with("error", "You cannot delete your own account."));
    }

    let user = User::query().find_or_fail(id).await?;
    ensure_admin_remains(&user, "deleted").await?;
    let old_values = json!({"name": user.name, "email": user.email, "role": user.role});
    User::query().filter(User::id.eq(id)).delete().await?;
    audit_logs::record(
        "user.deleted",
        Some("user"),
        Some(&id.to_string()),
        Some(old_values),
        None,
    )
    .await;
    tracing::info!(user_id = id, actor_id = actor.id, "Admin deleted a user");
    Ok(Redirect::back().with("status", "User deleted successfully."))
}

pub async fn bulk_delete(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<BulkDeleteUsers>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserManagementPolicy::delete, ()).await?;
    if form.user_ids.contains(&actor.id) {
        return Ok(Redirect::back().with("error", "You cannot delete your own account."));
    }

    let users = User::query().get().await?;
    let selected: Vec<_> = users.iter().filter(|user| form.user_ids.contains(&user.id)).collect();
    if selected.len() != form.user_ids.len() {
        laravel::validation::invalid!(user_ids => "One or more selected users do not exist.");
    }
    let mut admin_ids = Vec::new();
    for user in &users {
        if user.has_role_name("admin").await? {
            admin_ids.push(user.id);
        }
    }
    let selected_admin_count = selected.iter().filter(|user| admin_ids.contains(&user.id)).count();
    if admin_ids.len().saturating_sub(selected_admin_count) == 0 {
        return Ok(Redirect::back().with("error", "Cannot delete the last admin user."));
    }

    let selected_ids: Vec<_> = selected.iter().map(|user| user.id).collect();
    let deleted_emails: Vec<_> = selected.iter().map(|user| user.email.clone()).collect();
    db::transaction(async |_| {
        for id in selected_ids {
            User::query().filter(User::id.eq(id)).delete().await?;
        }
        Ok(())
    })
    .await?;

    let count = form.user_ids.len();
    audit_logs::record(
        "user.bulk_deleted",
        Some("user"),
        None,
        Some(json!({"user_ids": form.user_ids, "emails": deleted_emails})),
        None,
    )
    .await;
    tracing::info!(actor_id = actor.id, count, "Admin bulk-deleted users");
    let message = if count == 1 {
        "User deleted successfully.".to_owned()
    } else {
        format!("{count} users deleted successfully.")
    };
    Ok(Redirect::back().with("status", message))
}

pub async fn reset_password(
    Authenticated(actor): Authenticated<User>,
    Params(id): Params<i64>,
    passwords: Passwords<User>,
    Valid(form): Valid<ResetUserPassword>,
) -> laravel::Result<Redirect> {
    actor.authorize(UserManagementPolicy::update, ()).await?;
    if id == actor.id {
        return Ok(Redirect::back().with("error", "Use your profile settings to change your own password."));
    }
    let user = User::query().find_or_fail(id).await?;
    passwords.send_reset_link(&user.email).await?;
    audit_logs::record(
        "user.password_reset_sent",
        Some("user"),
        Some(&user.id.to_string()),
        None,
        Some(json!({"email": user.email, "reason": form.reason})),
    )
    .await;
    tracing::info!(
        user_id = id,
        actor_id = actor.id,
        reason = form.reason.as_deref().unwrap_or(""),
        "Admin sent a password reset link"
    );
    Ok(Redirect::back().with("status", format!("Password reset link sent to {}.", user.email)))
}

async fn ensure_email_available(email: &str, user_id: i64) -> laravel::Result<()> {
    if User::query()
        .filter(User::email.eq(email))
        .filter(User::id.ne(user_id))
        .first()
        .await?
        .is_some()
    {
        laravel::validation::invalid!(email => "This email address is already registered.");
    }
    Ok(())
}

async fn ensure_admin_remains(user: &User, new_role: &str) -> laravel::Result<()> {
    if user.has_role_name("admin").await? && new_role != "admin" {
        let mut admin_count = 0;
        for candidate in User::query().get().await? {
            if candidate.has_role_name("admin").await? {
                admin_count += 1;
            }
        }
        if admin_count <= 1 {
            return Err(laravel::abort(403));
        }
    }
    Ok(())
}

fn validate_role(role: &str) -> laravel::Result<()> {
    if !ROLES.contains(&role) {
        laravel::validation::invalid!(role => "Select a valid user role.");
    }
    Ok(())
}
