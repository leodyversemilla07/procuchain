use app::models::{Notification, User};
use laravel::{
    model::{create, update},
    testing::prelude::*,
};
use serde_json::json;

async fn notification(user: &User, read: bool, pr_number: &str) -> laravel::Result<Notification> {
    create!(Notification {
        user_id: user.id,
        kind: "info",
        data: json!({
            "title": "Stage Update",
            "pr_number": pr_number,
            "procurement_title": "Test procurement",
        }),
        read_at: read.then(laravel::now),
        ..
    })
    .await
}

#[laravel::test]
async fn notifications_page_shows_only_the_authenticated_users_records(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let read = notification(&user, true, "PR-2026-001").await?;
    let unread = notification(&user, false, "PR-2026-002").await?;
    notification(&other_user, false, "PR-2026-003").await?;

    app.get("/notifications")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("notifications")
        .equals("notifications.0.id", unread.id)
        .equals("notifications.1.id", read.id)
        .equals("unread_count", 1)
        .equals("has_more", false);

    app.get("/notifications?filter=unread")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("notifications")
        .equals("notifications.0.id", unread.id)
        .equals("unread_count", 1);

    Ok(())
}

#[laravel::test]
async fn notification_pages_use_cursor_pagination(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    for index in 0..16 {
        notification(&user, false, &format!("PR-2026-{index:03}")).await?;
    }

    app.get("/notifications")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("notifications")
        .has("next_cursor")
        .equals("has_more", true);

    Ok(())
}

#[laravel::test]
async fn secretariat_users_are_redirected_to_their_dashboard(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("bac_secretariat".to_owned())
    })
    .await?;

    app.get("/notifications")
        .acting_as(&user)
        .await
        .assert_redirect_to("/bac-secretariat/dashboard");

    Ok(())
}

#[laravel::test]
async fn users_can_only_mark_their_own_notifications_as_read(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let own = notification(&user, false, "PR-2026-001").await?;
    let other = notification(&other_user, false, "PR-2026-002").await?;

    app.post(format!("/notifications/{}/mark-as-read", other.id))
        .acting_as(&user)
        .await
        .assert_status(404);

    app.post(format!("/notifications/{}/mark-as-read", own.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    assert!(Notification::find_or_fail(own.id).await?.read_at.is_some());
    assert!(Notification::find_or_fail(other.id).await?.read_at.is_none());

    Ok(())
}

#[laravel::test]
async fn mark_all_as_read_only_updates_the_authenticated_users_unread_notifications(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let own_unread = notification(&user, false, "PR-2026-001").await?;
    let own_read = notification(&user, true, "PR-2026-002").await?;
    let other_unread = notification(&other_user, false, "PR-2026-003").await?;

    app.post("/notifications/mark-all-as-read")
        .acting_as(&user)
        .await
        .assert_redirect();

    assert!(Notification::find_or_fail(own_unread.id).await?.read_at.is_some());
    assert!(Notification::find_or_fail(own_read.id).await?.read_at.is_some());
    assert!(Notification::find_or_fail(other_unread.id).await?.read_at.is_none());

    Ok(())
}
