use laravel::auth::Authenticated;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{BlockedIp, BlockedIpPolicy, User};
use crate::services::audit_logs;

#[laravel::input]
#[validate(authenticated)]
pub struct BlockIp {
    #[validate(required, ip)]
    ip_address: String,
    #[validate(max_length(255))]
    reason: Option<String>,
    #[validate(max_length(32))]
    duration: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UnblockIp {
    #[validate(required, ip)]
    ip_address: String,
}

/// The list of blocked addresses.
pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(BlockedIpPolicy::manage, ()).await?;

    Ok(Json(json!({
        "success": true,
        "data": blocked_ips().await?,
    })))
}

/// Block an address, replacing any existing block.
pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<BlockIp>,
) -> laravel::Result<Redirect> {
    actor.authorize(BlockedIpPolicy::manage, ()).await?;

    let reason = form
        .reason
        .filter(|reason| !reason.trim().is_empty())
        .unwrap_or_else(|| "Blocked due to suspicious activity".to_owned());
    let expires_at = match form.duration.as_deref() {
        Some("temporary") => Some(laravel::now().plus(30.days())),
        _ => None,
    };

    let existing = BlockedIp::query()
        .filter(BlockedIp::ip_address.eq(&form.ip_address))
        .first()
        .await?;

    match existing {
        Some(mut block) => {
            update!(block {
                blocked_by: Some(actor.id),
                reason: Some(reason.clone()),
                expires_at,
                is_active: true,
            })
            .await?;
        }
        None => {
            create!(BlockedIp {
                ip_address: form.ip_address.clone(),
                blocked_by: Some(actor.id),
                reason: Some(reason.clone()),
                expires_at,
                is_active: true,
            })
            .await?;
        }
    }

    audit_logs::record(
        "security.ip_blocked",
        Some("blocked_ip"),
        Some(&form.ip_address),
        None,
        Some(json!({"reason": reason.clone(), "duration": form.duration.as_deref().unwrap_or("permanent")})),
    )
    .await;
    tracing::info!(
        ip_address = form.ip_address,
        actor_id = actor.id,
        reason = reason,
        "Admin blocked an IP address"
    );

    Ok(Redirect::back().with("status", "IP address blocked successfully."))
}

/// Lift an existing block.
pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<UnblockIp>,
) -> laravel::Result<Redirect> {
    actor.authorize(BlockedIpPolicy::manage, ()).await?;

    let block = BlockedIp::query()
        .filter(BlockedIp::ip_address.eq(&form.ip_address))
        .first()
        .await?;

    match block {
        Some(mut block) => {
            update!(block { is_active: false }).await?;
            audit_logs::record(
                "security.ip_unblocked",
                Some("blocked_ip"),
                Some(&form.ip_address),
                None,
                None,
            )
            .await;
            tracing::info!(
                ip_address = form.ip_address,
                actor_id = actor.id,
                "Admin unblocked an IP address"
            );

            Ok(Redirect::back().with("status", "IP address unblocked successfully."))
        }
        None => Ok(Redirect::back().with("error", "IP address not found in blocked list.")),
    }
}

async fn blocked_ips() -> laravel::Result<Vec<Value>> {
    let blocks = BlockedIp::query().order_by(BlockedIp::created_at.desc()).get().await?;

    Ok(blocks
        .into_iter()
        .map(|block| {
            json!({
                "id": block.id,
                "ip_address": block.ip_address,
                "blocked_by": block.blocked_by,
                "reason": block.reason,
                "expires_at": block.expires_at,
                "is_active": block.is_active,
                "created_at": block.created_at,
            })
        })
        .collect())
}
