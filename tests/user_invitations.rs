use app::mail::UserInvitationEmail;
use app::models::{User, UserInvitation};
use laravel::{
    mail,
    model::{create, update},
    testing::prelude::*,
};
use serde_json::json;

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned())
    })
    .await?;
    Ok(user)
}

async fn secretariat() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned())
    })
    .await?;
    Ok(user)
}

async fn invitation(admin: &User, email: &str) -> laravel::Result<UserInvitation> {
    create!(UserInvitation {
        email,
        name: "Invitee",
        role: "bac_secretariat",
        token: laravel::str::random(64),
        invited_by: admin.id,
        expires_at: laravel::now().plus(7.days()),
        accepted_at: None,
        user_id: None,
        revoked: false,
        revoked_at: None,
        revoked_by: None,
        ..
    })
    .await
}

#[laravel::test]
async fn only_admins_can_manage_invitations(app: Application) -> laravel::Result<()> {
    let user = secretariat().await?;
    app.get("/admin/invitations").acting_as(&user).await.assert_status(403);
    app.post("/admin/invitations")
        .acting_as(&user)
        .json(json!({"name":"Invitee","email":"invitee@example.com","role":"hope"}))
        .await
        .assert_status(403);
    Ok(())
}

#[laravel::test]
async fn admins_can_list_invitations_with_php_page_contract(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let invitation = invitation(&admin, "invitee@example.com").await?;

    app.get("/admin/invitations")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/user-invitations")
        .equals("invitations.0.email", &invitation.email)
        .equals("invitations.0.role_display", "Bac Secretariat")
        .equals("invitations.0.status", "pending")
        .equals("invitations.0.is_pending", true)
        .equals("roles.0", "bac_secretariat");

    Ok(())
}

#[laravel::test]
async fn admins_can_send_and_resend_invitation_emails(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let sent = mail::fake();

    app.post("/admin/invitations")
        .acting_as(&admin)
        .json(json!({
            "name": "New Invitee",
            "email": "NEW.INVITEE@example.com",
            "role": "hope",
        }))
        .await
        .assert_redirect();

    let invitation = UserInvitation::query()
        .filter(UserInvitation::email.eq("new.invitee@example.com"))
        .first_or_fail()
        .await?;
    sent.assert_queued_where::<UserInvitationEmail>(|queued| {
        queued.has_to("new.invitee@example.com")
            && queued.mailable().name == "New Invitee"
            && queued.mailable().role_display == "Hope"
            && queued.mailable().accept_url.ends_with(&invitation.token)
    });

    app.post(format!("/admin/invitations/{}/resend", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    sent.assert_queued_times::<UserInvitationEmail>(2);

    Ok(())
}

#[laravel::test]
async fn admins_can_revoke_only_unaccepted_invitations(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let invitation = invitation(&admin, "revoke@example.com").await?;

    app.delete(format!("/admin/invitations/{}", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let invitation = UserInvitation::query().find_or_fail(invitation.id).await?;
    assert!(invitation.revoked);
    assert_eq!(invitation.revoked_by, Some(admin.id));

    app.post(format!("/admin/invitations/{}/resend", invitation.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    Ok(())
}
