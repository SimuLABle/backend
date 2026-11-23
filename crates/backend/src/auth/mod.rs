use std::{sync::Arc, time::Duration};

use better_auth::{
    AuthConfig, BetterAuth,
    config::IdGeneration,
    middleware::RateLimitConfig,
    plugin::AuthPlugin,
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
    config.advanced.use_secure_cookies = Some(true);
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
        .plugin(AccountManagementPlugin::new())
        .plugin(
            OAuthPlugin::new()
                .add_provider(
                    "google",
                    OAuthProvider::google("GOOGLE_CLIENT_ID", "GOOGLE_CLIENT_SECRET"),
                )
                .add_provider(
                    "github",
                    OAuthProvider::github("GITHUB_CLIENT_ID", "GITHUB_CLIENT_SECRET"),
                )
                .add_provider(
                    "discord",
                    OAuthProvider::discord("DISCORD_CLIENT_ID", "DISCORD_CLIENT_SECRET"),
                ),
        )
        .plugin(
            AdminPlugin::new()
                .default_role(Role::User)
                .admin_roles(vec![Role::Admin.into()])
                .default_ban_reason("No reason specified".to_string())
                .default_ban_expires_in((60 * 60 * 24) as f64) // Default ban time = 1 day
                .allow_impersonating_admins(false),
        )
        .rate_limit(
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
        )
        .build()
        .await?;

    Ok(Arc::new(auth))
}
