use laravel::http::{Next, Response, middleware};
use laravel::prelude::Request;

#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let is_production = laravel::config().app.env.is_production();
    let response = next.run(request).await;

    let mut response = response
        .with_header("X-Frame-Options", "SAMEORIGIN")
        .with_header("X-Content-Type-Options", "nosniff")
        .with_header("Referrer-Policy", "no-referrer-when-downgrade")
        .with_header("Content-Security-Policy", content_security_policy(is_production))
        .with_header(
            "Permissions-Policy",
            "geolocation=(), microphone=(), camera=(), payment=(), usb=(), magnetometer=(), gyroscope=()",
        )
        .with_header("X-XSS-Protection", "1; mode=block");

    if is_production {
        response = response.with_header(
            "Strict-Transport-Security",
            "max-age=31536000; includeSubDomains; preload",
        );
    }

    response
}

pub fn content_security_policy(is_production: bool) -> &'static str {
    if is_production {
        "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; font-src 'self' data:; worker-src 'self' blob:; object-src 'self' blob:; frame-src 'self' blob:; frame-ancestors 'self'; base-uri 'self'; form-action 'self'"
    } else {
        "default-src 'self'; script-src 'self' 'unsafe-inline' 'unsafe-eval' https: http://127.0.0.1:5173 http://localhost:5173; style-src 'self' 'unsafe-inline' https: http://127.0.0.1:5173 http://localhost:5173; img-src 'self' data: blob: https:; connect-src 'self' https: wss: ws://127.0.0.1:5173 ws://localhost:5173 http://127.0.0.1:5173 http://localhost:5173; font-src 'self' data: https: http://127.0.0.1:5173 http://localhost:5173; worker-src 'self' blob:; object-src 'self' blob:; frame-src 'self' blob:; frame-ancestors 'self'; base-uri 'self'; form-action 'self'"
    }
}
