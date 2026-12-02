use laravel::foundation::ApplicationBuilder;
use laravel::prelude::*;
use laravel::validation::PasswordRule;
use laravel::{Application, inertia, model};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::User;
use crate::routes;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            if app.config().app.env.is_production() {
                app.instance(PasswordRule::min(12).letters().mixed_case().numbers().symbols());
            }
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
        .with_errors(|errors, _| {
            errors.respond(|response, _error, request| {
                if response.status() == 419 && request.header("X-Inertia").is_some() {
                    return Redirect::back()
                        .status(303)
                        .with("status", "The page expired. Please try again.")
                        .into_response();
                }

                response
            });
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
