use laravel::auth::{Auth, EmailVerification};
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::json;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileUpdate {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
pub struct ProfileDelete {
    password: Option<Password>,
}

impl ValidatesRequest for ProfileDelete {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let has_password = request.user::<User>().await?.is_some_and(|user| user.has_password());

        if !has_password {
            return Ok(rules);
        }

        Ok(rules.field("password", [Rule::required(), Rule::current_password()]))
    }
}

pub async fn edit(user: Authenticated<User>) -> Page {
    head::merge(Head::new().title("Profile settings"));

    inertia::render(
        "settings/Profile",
        props! {
            mustVerifyEmail => true,
            hasPassword => user.has_password(),
        },
    )
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<ProfileUpdate>,
) -> laravel::Result<Redirect> {
    if form.email == user.email {
        update!(user { name: &form.name }).await?;
    } else {
        update!(user {
            name: &form.name,
            email: &form.email,
            email_verified_at: None
        })
        .await?;

        verification.send_link(&user).await?;
    }

    inertia::flash("toast", json!({ "type": "success", "message": "Profile updated." }))?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    inertia: Inertia,
    Valid(_form): Valid<ProfileDelete>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;

    user.delete().await?;

    inertia.clear_history();

    Ok(Redirect::to("/"))
}
