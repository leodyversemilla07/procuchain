use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::SecurityHeaders as FrameworkSecurityHeaders;
use laravel::{Application, inertia, model};
use tracing_subscriber::Layer;
use tracing_subscriber::filter::LevelFilter;

use crate::http::middleware::{
    HandleInertiaRequests, check_blocked_ip_middleware, example_middleware, security_headers_middleware,
};
use crate::models::User;
use crate::routes;
use spatie_permission::{Role, service_provider};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_providers(|providers| {
            providers.add(service_provider::<User, Role>());
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            middleware
                .remove::<FrameworkSecurityHeaders>()
                .append(security_headers_middleware);

            middleware.web(|web| {
                web.append(check_blocked_ip_middleware)
                    .append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware);
            });
        })
        .with_logging(|logging, _| {
            logging.layer(sentry::integrations::tracing::ErrorLayer::new().with_filter(LevelFilter::ERROR));
            logging.layer(sentry::integrations::tracing::LogLayer::new().with_filter(LevelFilter::ERROR));
        })
        .with_services(|app| {
            app.singleton(|_| async { Ok(sentry::init(sentry::ClientOptions::new())) });
        })
        .booted(|app| async move { app.resolve::<sentry::ClientInitGuard>().await.map(drop) })
}

pub fn create() -> Application {
    configure().create()
}
