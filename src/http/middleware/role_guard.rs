use laravel::auth::Auth;
use laravel::http::{Next, Request, Response, middleware};

use crate::models::User;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UserRole {
    Admin,
    BacSecretary,
    BacChairman,
    Hope,
}

impl UserRole {
    pub fn name(self) -> &'static str {
        match self {
            UserRole::Admin => "admin",
            UserRole::BacSecretary => "bac_secretariat",
            UserRole::BacChairman => "bac_chairman",
            UserRole::Hope => "hope",
        }
    }
}

#[middleware]
pub async fn ensure_role(auth: Auth<User>, request: Request, next: Next, role: UserRole) -> laravel::Result<Response> {
    let allowed = match auth.user().await? {
        Some(user) => user.has_role_name(role.name()).await?,
        None => false,
    };

    laravel::abort_unless(allowed, 403)?;

    Ok(next.run(request).await)
}
