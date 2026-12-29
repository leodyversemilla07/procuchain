use laravel::foundation::Inspiring;
use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::{Value, json};
use spatie_permission::HasRoles;

use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let role_names = if let Some(user) = user.as_ref() {
            user.get_role_names().await?
        } else {
            Vec::new()
        };
        let role = role_names
            .first()
            .cloned()
            .or_else(|| user.as_ref().and_then(|user| user.role.clone()));
        let permissions = if let Some(user) = user.as_ref() {
            user.get_all_permissions()
                .await?
                .into_iter()
                .map(|permission| permission.name)
                .collect()
        } else {
            Vec::new()
        };
        let inspiring = laravel::resolve::<Inspiring>().await?;
        let can = if let Some(user) = user.as_ref() {
            json!({
                "manageProcurement": user.can_manage_procurement().await?,
                "approveProcurement": user.can_approve_procurement().await?,
                "manageDocuments": user.can_manage_documents().await?,
                "viewDocuments": user.can_view_documents().await?,
                "manageStages": user.can_manage_stages().await?,
                "accessBlockchain": user.can_access_blockchain().await?,
                "manageUsers": user.can_manage_users().await?,
            })
        } else {
            json!({
                "manageProcurement": false,
                "approveProcurement": false,
                "manageDocuments": false,
                "viewDocuments": false,
                "manageStages": false,
                "accessBlockchain": false,
                "manageUsers": false,
            })
        };
        let auth = json!({
            "user": user.map(|user| json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "role": role.clone(),
                "blockchain_address": user.blockchain_address,
                "avatar": "",
            })),
            "role": role,
            "roles": role_names,
            "permissions": permissions,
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

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

fn quote(value: &str) -> Value {
    let (message, author) = value.split_once(" - ").unwrap_or((value, ""));

    json!({
        "message": message.trim(),
        "author": author.trim(),
    })
}
