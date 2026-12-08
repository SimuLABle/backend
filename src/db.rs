use sea_orm::{Database, DatabaseConnection, DbErr, RuntimeErr, SqlxError};
use secrecy::{ExposeSecret, SecretString};

use crate::config::DatabaseConfig;

fn make_db_url(database_config: &DatabaseConfig) -> SecretString {
    let DatabaseConfig {
        name,
        user,
        password,
        host,
        port,
    } = database_config;

    SecretString::from(format!(
        "postgres://{user}:{}@{host}:{port}/{name}",
        password.expose_secret()
    ))
}

pub async fn connect(database_config: &DatabaseConfig) -> Result<DatabaseConnection, DbErr> {
    Database::connect(make_db_url(database_config).expose_secret()).await
}
