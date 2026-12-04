use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    let users = [
        ("Test Admin", "test@example.com", "admin"),
        ("Test Secretariat", "secretariat@example.com", "bac_secretariat"),
        ("Test Chairman", "chairman@example.com", "bac_chairman"),
        ("Test HOPE", "hope@example.com", "hope"),
    ];

    for (name, email, role) in users {
        User::update_or_create(
            User::email.eq(email),
            create!(User {
                name,
                role: Some(role.to_owned()),
                email_verified_at: laravel::now(),
                password: "password",
                ..
            }),
        )
        .await?;
    }

    Ok(())
}
