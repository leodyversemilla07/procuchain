mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    let user: Option<User> = match request.user().await {
        Ok(user) => user,
        Err(error) => {
            tracing::error!(%error, "Failed to resolve actor for audit context");
            None
        }
    };
    laravel::context::add_hidden(
        "audit_context",
        crate::services::audit_logs::AuditContext {
            user_id: user.as_ref().map(|user| user.id),
            ip_address: Some(request.ip().to_string()),
            user_agent: request.header("user-agent").map(str::to_owned),
            actor_name: user.as_ref().map(|user| user.name.clone()),
            blockchain_address: user.and_then(|user| user.blockchain_address),
        },
    );
    next.run(request).await
}
