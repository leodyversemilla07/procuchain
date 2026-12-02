use laravel::prelude::*;

use crate::http::handlers::{auth, invitations};
use laravel::auth::Authenticate;

pub fn routes(route: &mut Router) {
    route.inertia("/", "home");
    route.inertia("/about", "about");
    route.inertia("/team", "team");
    route.inertia("/contact", "contact");
    route.inertia("/privacy", "privacy");
    route.inertia("/terms", "terms");
    route.get("/invitation/{token}", invitations::show);
    route.post("/invitation/{token}/accept", invitations::accept);
    auth::guest_routes(route);

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", auth::logout);
    });

    route.fallback(async || laravel::abort(404));
}
