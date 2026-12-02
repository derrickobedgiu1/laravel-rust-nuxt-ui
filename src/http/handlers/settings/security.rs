use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde_json::json;

use crate::http::handlers::auth::PASSWORD_RULES;
use crate::models::User;

#[laravel::input]
pub struct PasswordUpdate {
    current_password: Option<Password>,
    #[validate(required, password, confirmed)]
    password: Password,
}

impl ValidatesRequest for PasswordUpdate {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    // Users who signed up through a social provider have no password to confirm yet...
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let has_password = request.user::<User>().await?.is_some_and(|user| user.has_password());

        if !has_password {
            return Ok(rules);
        }

        Ok(rules.field("current_password", [Rule::required(), Rule::current_password()]))
    }
}

pub async fn edit(user: Authenticated<User>) -> Page {
    head::merge(Head::new().title("Security settings"));

    inertia::render(
        "settings/Security",
        props! {
            passwordRules => PASSWORD_RULES,
            hasPassword => user.has_password(),
        },
    )
}

pub async fn update(auth: Auth<User>, Valid(form): Valid<PasswordUpdate>) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    inertia::flash("toast", json!({ "type": "success", "message": "Password updated." }))?;

    Ok(Redirect::back())
}
