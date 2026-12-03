use app::mail::{AccountLockedEmail, AccountUnlockedEmail};
use app::models::User;
use laravel::{mail, model::update, testing::prelude::*};

async fn admin() -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    update!(user {
        role: Some("admin".to_owned())
    })
    .await?;
    Ok(user)
}

#[laravel::test]
async fn three_failed_password_attempts_temporarily_lock_the_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let sent = mail::fake();

    for _ in 0..3 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "incorrect-password")])
            .await
            .assert_invalid(&["email"]);
    }

    let locked = User::find_or_fail(user.id).await?;
    assert!(locked.account_locked);
    assert_eq!(locked.failed_login_attempts, 3);
    assert!(locked.lock_expires_at.is_some());
    sent.assert_sent_where::<AccountLockedEmail>(|mail| mail.has_to(&user.email));

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn expired_account_locks_clear_before_login(app: Application) -> laravel::Result<()> {
    let mut user = User::factory().create().await?;
    let sent = mail::fake();
    update!(user {
        account_locked: true,
        locked_at: Some(laravel::now().minus(31.minutes())),
        lock_expires_at: Some(laravel::now().minus(1.minutes())),
        failed_login_attempts: 3,
        last_failed_login_at: Some(laravel::now().minus(31.minutes())),
        locked_reason: Some("Expired test lock".to_owned()),
    })
    .await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    let unlocked = User::find_or_fail(user.id).await?;
    assert!(!unlocked.account_locked);
    assert_eq!(unlocked.failed_login_attempts, 0);
    assert!(unlocked.lock_expires_at.is_none());
    sent.assert_sent_where::<AccountUnlockedEmail>(|mail| {
        mail.has_to(&user.email) && mail.mailable().was_auto_unlocked
    });

    Ok(())
}

#[laravel::test]
async fn admins_can_review_and_unlock_accounts(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let mut user = User::factory().create().await?;
    update!(user {
        account_locked: true,
        locked_at: Some(laravel::now()),
        lock_expires_at: Some(laravel::now().plus(30.minutes())),
        failed_login_attempts: 3,
        locked_reason: Some("Failed authentication attempts".to_owned()),
    })
    .await?;

    app.get("/admin/accounts/locked")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/locked-accounts")
        .equals("lockedAccounts.0.id", user.id)
        .equals("lockedAccounts.0.is_currently_locked", true);

    app.post(format!("/admin/accounts/{}/unlock", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let unlocked = User::find_or_fail(user.id).await?;
    assert!(!unlocked.account_locked);
    assert_eq!(unlocked.failed_login_attempts, 0);
    assert!(unlocked.locked_reason.is_none());

    Ok(())
}

#[laravel::test]
async fn admins_can_manually_lock_accounts_but_cannot_lock_themselves(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let user = User::factory().create().await?;

    app.post(format!("/admin/accounts/{}/lock", user.id))
        .acting_as(&admin)
        .json(serde_json::json!({"reason":"Security review","duration_hours":2}))
        .await
        .assert_redirect();

    let locked = User::find_or_fail(user.id).await?;
    assert!(locked.account_locked);
    assert_eq!(locked.locked_reason.as_deref(), Some("Security review"));

    app.post(format!("/admin/accounts/{}/lock", admin.id))
        .acting_as(&admin)
        .json(serde_json::json!({"reason":"Self lock"}))
        .await
        .assert_redirect();

    let admin = User::find_or_fail(admin.id).await?;
    assert!(!admin.account_locked);

    Ok(())
}

#[laravel::test]
async fn admins_can_bulk_unlock_and_reset_failed_attempts(app: Application) -> laravel::Result<()> {
    let admin = admin().await?;
    let mut first = User::factory().create().await?;
    let mut second = User::factory().create().await?;
    for user in [&mut first, &mut second] {
        update!(user {
            account_locked: true,
            locked_at: Some(laravel::now()),
            lock_expires_at: Some(laravel::now().plus(30.minutes())),
            failed_login_attempts: 5,
        })
        .await?;
    }

    app.post("/admin/accounts/bulk-unlock")
        .acting_as(&admin)
        .json(serde_json::json!({"account_ids":[first.id, second.id]}))
        .await
        .assert_redirect();

    for id in [first.id, second.id] {
        let user = User::find_or_fail(id).await?;
        assert!(!user.account_locked);
        assert_eq!(user.failed_login_attempts, 0);
    }

    app.post("/admin/accounts/bulk-reset-attempts")
        .acting_as(&admin)
        .json(serde_json::json!({"account_ids":[first.id, second.id]}))
        .await
        .assert_redirect();

    Ok(())
}

#[laravel::test]
async fn non_admins_cannot_manage_locked_accounts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/admin/accounts/locked")
        .acting_as(&user)
        .await
        .assert_status(403);
    Ok(())
}
