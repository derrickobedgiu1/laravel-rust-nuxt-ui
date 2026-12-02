pub mod email_verification;
pub mod email_verification_notification;
pub mod new_password;
pub mod password_reset_link;
pub mod registration;
pub mod session;
pub mod social_callback;
pub mod social_redirect;
pub mod verify_email;

/// Feeds the `passwordrules` attribute so password managers generate passwords the app accepts.
pub const PASSWORD_RULES: &str = "minlength: 8;";
