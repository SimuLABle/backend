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
    loop {
        match Database::connect(make_db_url(database_config).expose_secret()).await {
            Ok(connection) => return Ok(connection),
            Err(DbErr::Conn(RuntimeErr::SqlxError(err))) => {
                if matches!(err.as_ref(), SqlxError::PoolTimedOut) {
                    eprintln!("Could not connect to the database, retrying...");
                } else {
                    return Err(DbErr::Conn(RuntimeErr::SqlxError(err)));
                }
            }
            Err(err) => return Err(err),
        }
    }
}
