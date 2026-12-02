use app::models::User;
use laravel::rate_limit::{self, Limit};
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_login_screen_renders(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .component("auth/Login")
        .equals("canResetPassword", true);
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn users_cannot_log_in_with_a_wrong_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logins_are_rate_limited(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let key = format!("login:{}|127.0.0.1", user.email);

    for _ in 0..5 {
        rate_limit::hit(&key, Limit::per_minute(5)).await?;
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_too_many_requests()
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_are_sent_away_from_the_login_screen(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}
