use std::{sync::Arc, time::Duration};

use better_auth::{
    AuthConfig, BetterAuth,
    config::IdGeneration,
    middleware::RateLimitConfig,
    plugins::{
        AccountManagementPlugin, AdminPlugin, EmailPasswordPlugin, OAuthPlugin,
        PasswordManagementPlugin, SessionManagementPlugin, oauth::OAuthProvider,
    },
    seaorm::SeaOrmStore,
};
use sea_orm::DatabaseConnection;

pub use auth_schema::{AppAuthSchema, AppPluginSchema};

use crate::role::Role;

mod auth_schema;

pub type Auth = BetterAuth<AppAuthSchema>;

pub async fn build(
    db: DatabaseConnection,
    secret: &str,
    base_url: &str,
) -> Result<Arc<Auth>, Box<dyn std::error::Error>> {
    let mut config = AuthConfig::new(secret)
        .password_min_length(8)
        .base_url(base_url);
    config.advanced.default_cookie_attributes.http_only = Some(true);
    config.advanced.database.generate_id = Some(IdGeneration::Uuid);

    let store = SeaOrmStore::<AppAuthSchema>::new(config.clone(), db)
        .with_plugin_schema::<AppPluginSchema>();

    let auth = BetterAuth::<AppAuthSchema>::new(config)
        .store(store)
        .plugin(
            EmailPasswordPlugin::new()
                .username(true)
                .enable_signup(true),
        )
        .plugin(SessionManagementPlugin::new())
        .plugin(PasswordManagementPlugin::new())
        .plugin(AccountManagementPlugin::new());

    if (cfg!(not(debug_assertions))) {
        let providers = OAuthPlugin::new();

        if (cfg!(feature = "with-google-provider")) {
            providers.add_provider(
                "google",
                OAuthProvider::google(
                    std::env::var("GOOGLE_CLIENT_ID")
                        .expect("GOOGLE_CLIENT_ID is not set!")
                        .into(),
                    std::env::var("GOOGLE_CLIENT_SECRET")
                        .expect("GOOGLE_CLIENT_SECRET is not set!")
                        .into(),
                ),
            );
        }

        if (cfg!(feature = "with-github-provider")) {
            providers.add_provider(
                "github",
                OAuthProvider::github(
                    std::env::var("GITHUB_CLIENT_ID")
                        .expect("GITHUB_CLIENT_ID is not set!")
                        .into(),
                    std::env::var("GITHUB_CLIENT_SECRET")
                        .expect("GITHUB_CLIENT_SECRET is not set!")
                        .into(),
                ),
            );
        }

        if cfg!(feature = "with-discord-provider") {
            providers.add_provider(
                "discord",
                OAuthProvider::discord(
                    std::env::var("DISCORD_CLIENT_ID")
                        .expect("DISCORD_CLIENT_ID is not set!")
                        .into(),
                    std::env::var("DISCORD_CLIENT_SECRET")
                        .expect("DISCORD_CLIENT_SECRET is not set!")
                        .into(),
                ),
            );
        }
    }

    auth.plugin(
        AdminPlugin::new()
            .default_role(Role::User)
            .admin_roles(vec![Role::Admin.into()])
            .default_ban_reason("No reason specified".to_string())
            .default_ban_expires_in((60 * 60 * 24) as f64) // Default ban time = 1 day
            .allow_impersonating_admins(false),
    );

    auth.rate_limit(
        RateLimitConfig::new()
            // General API: 100 req/min
            .default_limit(Duration::from_secs(60), 100)
            // Sign-in: 10 req/min (brute-force protection)
            .endpoint("/sign-in/email", Duration::from_secs(60), 10)
            .endpoint("/sign-in/username", Duration::from_secs(60), 10)
            // Sign-up: 5 req/min (spam protection)
            .endpoint("/sign-up/email", Duration::from_secs(60), 5)
            // Password reset: 3 req/5min (abuse protection)
            .endpoint("/request-password-reset", Duration::from_secs(300), 3)
            // Disable rate limits in dev
            .enabled(cfg!(not(debug_assertions))),
    );

    Ok(Arc::new(auth.build().await?))
}
