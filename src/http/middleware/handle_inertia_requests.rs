use laravel::foundation::Inspiring;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let role = user.as_ref().and_then(|user| user.role.clone());
        let inspiring = laravel::resolve::<Inspiring>().await?;
        let can = json!({
            "manageProcurement": user.as_ref().is_some_and(User::can_manage_procurement),
            "approveProcurement": user.as_ref().is_some_and(User::can_approve_procurement),
            "manageDocuments": user.as_ref().is_some_and(User::can_manage_documents),
            "viewDocuments": user.as_ref().is_some_and(User::can_view_documents),
            "manageStages": user.as_ref().is_some_and(User::can_manage_stages),
            "accessBlockchain": user.as_ref().is_some_and(User::can_access_blockchain),
            "manageUsers": user.as_ref().is_some_and(User::can_manage_users),
        });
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
            "can": can,
        });

        let session = request.session().ok();
        let status = session.and_then(|session| session.get::<String>("status"));
        let error = session.and_then(|session| session.get::<String>("error"));
        let flash = json!({
            "success": session
                .and_then(|session| session.get::<String>("success").or_else(|| session.get("status"))),
            "error": session.and_then(|session| session.get::<String>("error")),
            "warning": session.and_then(|session| session.get::<String>("warning")),
            "info": session.and_then(|session| session.get::<String>("info")),
        });

        Ok(props! {
            name => laravel::config().app.name.clone(),
            quote => quote(inspiring.quote()),
            status => status,
            error => error,
            flash => flash,
            auth => auth,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("error")
    }
}

fn quote(value: &str) -> Value {
    let (message, author) = value.split_once(" - ").unwrap_or((value, ""));

    json!({
        "message": message.trim(),
        "author": author.trim(),
    })
}
