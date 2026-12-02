use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_registration_screen_renders(app: Application) {
    app.get("/register")
        .await
        .assert_inertia()
        .component("auth/Register")
        .has("passwordRules");
}

#[laravel::test]
async fn new_users_can_register(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Test User"),
            ("email", "Test@Example.com"),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("test@example.com"))
        .await?
        .expect("the user was registered");

    assert!(user.email_verified_at.is_none());
    mail.assert_queued_where::<VerificationEmail>(|email| email.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn registration_needs_a_unique_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .from("/register")
        .form([
            ("name", "Test User"),
            ("email", user.email.as_str()),
            ("password", "password"),
            ("password_confirmation", "password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn registration_needs_a_confirmed_password(app: Application) {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Test User"),
            ("email", "test@example.com"),
            ("password", "password"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();
}
