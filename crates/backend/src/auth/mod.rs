use std::{sync::Arc, time::Duration};

use better_auth::{
    AuthConfig, BetterAuth, config::IdGeneration, middleware::RateLimitConfig,
    plugins::EmailPasswordPlugin, seaorm::SeaOrmStore,
};
use sea_orm::DatabaseConnection;

pub use auth_schema::{AppAuthSchema, AppPluginSchema};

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
