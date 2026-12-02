use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::auth::{
    email_verification, email_verification_notification, new_password, password_reset_link, registration, session,
    social_callback, social_redirect, verify_email,
};
use crate::http::handlers::settings::{appearance, profile, security};
use crate::http::handlers::{dashboard, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", session::create);
        route.post("/login", session::store);

        route.get("/register", registration::create);
        route.post("/register", registration::store);

        route.get("/forgot-password", password_reset_link::create);
        route.post("/forgot-password", password_reset_link::store);
        route.get("/reset-password/{token}", new_password::create);
        route.post("/reset-password", new_password::store);

        route.get("/auth/{provider}/redirect", social_redirect::show);
        route.get("/auth/{provider}/callback", social_callback::show);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", session::destroy);

        route.get("/verify-email", email_verification::show);
        route
            .post(
                "/email/verification-notification",
                email_verification_notification::store,
            )
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", verify_email::show)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));

        route.redirect("/settings", "/settings/profile");
        route.get("/settings/profile", profile::edit);
        route.patch("/settings/profile", profile::update);
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);

            route.delete("/settings/profile", profile::destroy);

            route.get("/settings/security", security::edit);
            route
                .put("/settings/password", security::update)
                .middleware(Throttle::per_minute(6).bucket("password-update"));

            route.get("/settings/appearance", appearance::edit);
        });

    route.fallback(async || laravel::abort(404));
}
