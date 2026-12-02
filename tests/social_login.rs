use app::models::User;
use laravel::auth::social::{self, Provider};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn people_can_sign_up_with_google(app: Application) -> laravel::Result<()> {
    let social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123")
            .name("Taylor Otwell")
            .verified_email("taylor@example.com"),
    );

    app.get("/auth/google/redirect").await.assert_redirect();

    social.assert_redirected(Provider::GOOGLE);

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated();

    let user = User::first_where(User::email.eq("taylor@example.com"))
        .await?
        .expect("the user signed up");

    assert_eq!(user.name, "Taylor Otwell");
    assert_eq!(user.provider_id.as_deref(), Some("google-123"));
    assert!(user.email_verified_at.is_some());
    assert!(!user.has_password());

    Ok(())
}

#[laravel::test]
async fn returning_users_are_found_by_their_provider_id(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() {
        provider: Provider::GITHUB,
        provider_id: "github-123",
    })
    .await?;

    let _social = social::fake().with(
        Provider::GITHUB,
        social::User::fake("github-123").verified_email("changed@example.com"),
    );

    app.get("/auth/github/callback")
        .await
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn an_unverified_account_loses_its_password_when_linked(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").verified_email(&user.email),
    );

    app.get("/auth/google/callback").await.assert_authenticated_as(&user);

    let user = User::find_or_fail(user.id).await?;

    assert!(!user.has_password());
    assert!(user.email_verified_at.is_some());
    assert_eq!(user.provider_id.as_deref(), Some("google-123"));

    Ok(())
}

#[laravel::test]
async fn unverified_provider_emails_are_refused(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-123").unverified_email("taylor@example.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}

#[laravel::test]
async fn people_who_cancel_go_back_to_the_login_page(app: Application) {
    let _social = social::fake().denied(Provider::MICROSOFT);

    app.get("/auth/microsoft/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
}
