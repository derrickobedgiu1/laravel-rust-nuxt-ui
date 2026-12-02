use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_verification_notice_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/VerifyEmail");

    Ok(())
}

#[laravel::test]
async fn unverified_users_are_sent_to_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/settings/appearance")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");

    Ok(())
}

#[laravel::test]
async fn verified_users_are_sent_on_from_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn the_email_can_be_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get(link).acting_as(&user).await.assert_redirect_to("/dashboard");

    let user = User::find_or_fail(user.id).await?;
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn a_tampered_link_does_not_verify_the_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/email/verification-notification").acting_as(&user).await;

    let emails = mail.queued::<VerificationEmail>();
    let link = emails[0]
        .mailable()
        .url
        .replacen("/verify-email/", "/verify-email/0", 1);

    app.get(link).acting_as(&user).await.assert_redirect_to("/verify-email");

    let user = User::find_or_fail(user.id).await?;
    assert!(user.email_verified_at.is_none());

    Ok(())
}

#[laravel::test]
async fn verified_users_are_not_sent_another_link(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/email/verification-notification")
        .acting_as(&user)
        .await
        .assert_redirect_to("/dashboard");

    mail.assert_nothing_sent();

    Ok(())
}
