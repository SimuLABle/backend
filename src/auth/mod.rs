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
use secrecy::ExposeSecret;

use crate::{config::OAuthConfig, role::Role};

mod auth_schema;

const BAN_DEFAULT_SECS: f64 = 24.0 * 60.0 * 60.0; // Default ban time = 1 day

pub type Auth = BetterAuth<AppAuthSchema>;

fn oauth_plugin(config: &OAuthConfig) -> OAuthPlugin {
    config
        .iter()
        .fold(OAuthPlugin::new(), |plugin, (provider, creds)| {
            tracing::info!(provider = provider.name(), "OAuth provider enabled");
            plugin.add_provider(
                provider.name(),
                provider.constructor()(
                    creds.client_id.expose_secret(),
                    creds.client_secret.expose_secret(),
                ),
            )
        })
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
    oauth_config: &OAuthConfig,
    base_url: &str,
    frontend_origin: &str,
    engine_service_origin: &str,
) -> Result<Arc<Auth>, Box<dyn std::error::Error>> {
    let mut config = AuthConfig::new(secret)
        .password_min_length(8)
        .trusted_origin(frontend_origin)
        .trusted_origin(engine_service_origin)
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
        .plugin(oauth_plugin(oauth_config))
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
