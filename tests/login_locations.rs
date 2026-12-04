use app::jobs::resolve_login_location::ResolveLoginLocation;
use app::models::{User, UserLoginLog};
use app::notifications::NewLocationLogin;
use laravel::http::client;
use laravel::notification;
use laravel::queue;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_sign_in_from_a_public_address_queues_a_location_lookup(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post("/login")
        .with_ip([203, 0, 113, 10])
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    queue.assert_pushed_where::<ResolveLoginLocation>(|job| job.ip_address == "203.0.113.10" && job.login_log_id > 0);

    Ok(())
}

#[laravel::test]
async fn a_sign_in_from_the_local_network_skips_the_location_lookup(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    app.post("/login")
        .with_ip([127, 0, 0, 1])
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    queue.assert_not_pushed::<ResolveLoginLocation>();

    Ok(())
}

#[laravel::test]
async fn a_new_location_is_recorded_and_reported_to_the_user(app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let http = client::fake().with(
        "ip-api.com/*",
        json!({
            "status": "success",
            "country": "Philippines",
            "countryCode": "PH",
            "regionName": "Metro Manila",
            "city": "Manila",
            "isp": "Example Telecom",
        }),
    );
    let user = User::factory().create().await?;
    laravel::model::create!(UserLoginLog {
        user_id: Some(user.id),
        ip_address: "198.51.100.5".to_owned(),
        successful: true,
        login_at: laravel::now().timestamp(),
        ..
    })
    .await?;

    app.post("/login")
        .with_ip([203, 0, 113, 10])
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect();

    let login = UserLoginLog::query()
        .filter(UserLoginLog::successful.eq(true))
        .filter(UserLoginLog::ip_address.eq("203.0.113.10"))
        .first_or_fail()
        .await?;
    let job = ResolveLoginLocation {
        login_log_id: login.id,
        ip_address: login.ip_address.clone(),
    };

    app.job(job).await.assert_succeeded();

    let updated = UserLoginLog::find_or_fail(login.id).await?;
    assert_eq!(updated.location.as_deref(), Some("Manila, Metro Manila, Philippines"));

    notifications.assert_sent_to::<NewLocationLogin>(&user);
    http.assert_sent_count(1);

    Ok(())
}
