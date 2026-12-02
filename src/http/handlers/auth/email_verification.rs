use laravel::auth::MustVerifyEmail;
use laravel::head::{self, Head};
use laravel::inertia;
use laravel::prelude::*;

use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn show(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    head::merge(Head::new().title("Email verification"));

    inertia::render("auth/VerifyEmail", ()).into_response()
}
