use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

pub async fn show(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}
