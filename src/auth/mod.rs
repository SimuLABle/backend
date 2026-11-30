use std::{sync::Arc, time::Duration};

use better_auth::{
    AuthConfig, BetterAuth,
    config::IdGeneration,
    middleware::RateLimitConfig,
    plugins::{
        AccountManagementPlugin, AdminPlugin, EmailPasswordPlugin, OAuthPlugin,
        PasswordManagementPlugin, SessionManagementPlugin,
    },
    seaorm::SeaOrmStore,
};
use sea_orm::DatabaseConnection;

pub use auth_schema::{AppAuthSchema, AppPluginSchema};

use crate::role::Role;

mod auth_schema;

const BAN_DEFAULT_SECS: f64 = 24.0 * 60.0 * 60.0; // Default ban time = 1 day

pub type Auth = BetterAuth<AppAuthSchema>;

fn oauth_plugin() -> OAuthPlugin {
    #[allow(unused_mut)]
    let mut plugin = OAuthPlugin::new();

    #[cfg(feature = "with-google-provider")]
    {
        plugin = plugin.add_provider(
            "google",
            better_auth::plugins::oauth::OAuthProvider::google(
                &std::env::var("GOOGLE_CLIENT_ID").expect("GOOGLE_CLIENT_ID is not set!"),
                &std::env::var("GOOGLE_CLIENT_SECRET").expect("GOOGLE_CLIENT_SECRET is not set!"),
            ),
        );
    }

    #[cfg(feature = "with-github-provider")]
    {
        plugin = plugin.add_provider(
            "github",
            better_auth::plugins::oauth::OAuthProvider::github(
                &std::env::var("GITHUB_CLIENT_ID").expect("GITHUB_CLIENT_ID is not set!"),
                &std::env::var("GITHUB_CLIENT_SECRET").expect("GITHUB_CLIENT_SECRET is not set!"),
            ),
        );
    }

    #[cfg(feature = "with-discord-provider")]
    {
        plugin = plugin.add_provider(
            "discord",
            better_auth::plugins::oauth::OAuthProvider::discord(
                &std::env::var("DISCORD_CLIENT_ID").expect("DISCORD_CLIENT_ID is not set!"),
                &std::env::var("DISCORD_CLIENT_SECRET").expect("DISCORD_CLIENT_SECRET is not set!"),
            ),
        );
    }

    plugin
}

fn rate_limit_config() -> RateLimitConfig {
    RateLimitConfig::new()
        .default_limit(Duration::from_secs(60), 100)
        .endpoint("/sign-in/email", Duration::from_secs(60), 10)
        .endpoint("/sign-in/username", Duration::from_secs(60), 10)
        .endpoint("/sign-up/email", Duration::from_secs(60), 5)
        .endpoint("/request-password-reset", Duration::from_secs(300), 3)
        .enabled(cfg!(not(debug_assertions)))
}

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
        .plugin(AccountManagementPlugin::new())
        .plugin(oauth_plugin())
        .plugin(
            AdminPlugin::new()
                .default_role(Role::User)
                .admin_roles(vec![Role::Admin.into()])
                .default_ban_reason("No reason specified".to_string())
                .default_ban_expires_in(BAN_DEFAULT_SECS)
                .allow_impersonating_admins(false),
        )
        .rate_limit(rate_limit_config())
        .build()
        .await?;

    Ok(Arc::new(auth))
}
