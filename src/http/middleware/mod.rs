mod check_blocked_ip;
mod handle_inertia_requests;
mod role_guard;
mod security_headers;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

pub use check_blocked_ip::check_blocked_ip as check_blocked_ip_middleware;
pub use handle_inertia_requests::HandleInertiaRequests;
pub use role_guard::{UserRole, ensure_role};
pub use security_headers::security_headers as security_headers_middleware;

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
