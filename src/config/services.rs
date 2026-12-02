use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// The client IDs of the social login providers, used to offer only the configured ones.
#[derive(Debug, Clone, Section)]
pub struct SocialLogin {
    #[env("GOOGLE_CLIENT_ID")]
    pub google: Option<String>,
    #[env("GITHUB_CLIENT_ID")]
    pub github: Option<String>,
    #[env("MICROSOFT_CLIENT_ID")]
    pub microsoft: Option<String>,
}

impl SocialLogin {
    pub fn providers(&self) -> Vec<&'static str> {
        [
            ("google", &self.google),
            ("github", &self.github),
            ("microsoft", &self.microsoft),
        ]
        .into_iter()
        .filter(|(_, client_id)| client_id.as_deref().is_some_and(|id| !id.is_empty()))
        .map(|(provider, _)| provider)
        .collect()
    }
}
