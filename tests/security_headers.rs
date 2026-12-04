use app::models::BlockedIp;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn web_responses_include_the_security_headers(app: Application) -> laravel::Result<()> {
    app.get("/")
        .await
        .assert_ok()
        .assert_header("x-frame-options", "SAMEORIGIN")
        .assert_header("x-content-type-options", "nosniff")
        .assert_header("referrer-policy", "no-referrer-when-downgrade")
        .assert_header_contains("content-security-policy", "default-src 'self'")
        .assert_header_contains("permissions-policy", "geolocation=()")
        .assert_header_missing("strict-transport-security");

    Ok(())
}

#[laravel::test]
async fn an_active_ip_block_rejects_requests(app: Application) -> laravel::Result<()> {
    create!(BlockedIp {
        ip_address: "203.0.113.10",
        blocked_by: None::<i64>,
        reason: Some("Test block"),
        expires_at: None,
        is_active: true,
    })
    .await?;

    app.get("/").with_ip([203, 0, 113, 10]).await.assert_forbidden();

    Ok(())
}
