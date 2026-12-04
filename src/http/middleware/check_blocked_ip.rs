use laravel::http::{Next, Response, middleware};
use laravel::prelude::Request;

use crate::models::User;
use crate::services::login_logs;

#[middleware]
pub async fn check_blocked_ip(request: Request, next: Next) -> laravel::Result<Response> {
    let ip_address = request.ip().to_string();
    let is_admin = request
        .user()
        .await
        .ok()
        .flatten()
        .is_some_and(|user: User| user.role.as_deref() == Some("admin"));
    let can_manage_blocks = request.path().starts_with("/admin/login-logs");

    if (!is_admin || !can_manage_blocks) && login_logs::is_ip_blocked(&ip_address).await? {
        tracing::warn!(
            %ip_address,
            path = request.path(),
            user_agent = request.header("user-agent").unwrap_or_default(),
            "Blocked IP attempted access"
        );

        return Err(laravel::abort_with(
            403,
            "Your IP address has been blocked. Please contact the administrator if you believe this is an error.",
        ));
    }

    Ok(next.run(request).await)
}
