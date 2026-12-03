use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let role = user.as_ref().and_then(|user| user.role.clone());
        let manage_users = role.as_deref() == Some("admin");
        let manage_procurement = role.as_deref() == Some("bac_secretariat");
        let auth = json!({
            "user": user.map(|user| json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "role": user.role,
                "blockchain_address": user.blockchain_address,
                "avatar": "",
            })),
            "role": role,
            "can": {
                "manageProcurement": manage_procurement,
                "approveProcurement": false,
                "manageDocuments": false,
                "viewDocuments": false,
                "manageStages": false,
                "accessBlockchain": false,
                "manageUsers": manage_users,
            },
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            error => request.session().ok().and_then(|session| session.get::<String>("error")),
            auth => auth,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("error")
    }
}
