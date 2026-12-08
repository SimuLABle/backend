use std::{env, path::PathBuf};

use figment::{
    Figment,
    providers::{Env, Format, Yaml},
};
use secrecy::SecretString;
use serde::Deserialize;

use crate::error::ConfigError;

const SECRET_DIR_VAR: &str = "SECRET_DIR";
const SECRET_FILE_NAME: &str = ".secrets.yaml";

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub app_secret: SecretString,

    pub database: DatabaseConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub name: String,

    pub user: String,
    pub password: SecretString,

    pub host: String,
    pub port: u16,
}

impl AppConfig {
    pub fn load() -> Result<Self, ConfigError> {
        let secrets_dir_path = env::var_os(SECRET_DIR_VAR)
            .map(PathBuf::from)
            .unwrap_or(PathBuf::from("/run/secrets/"));
        let secrets_file_path = secrets_dir_path.join(SECRET_FILE_NAME);

        // Quick test in case Figment would ignore it
        std::fs::File::open(&secrets_file_path).map_err(|source| ConfigError::SecretsFile {
            path: secrets_file_path.clone(),
            source,
        })?;

        Figment::new()
            .merge(Env::prefixed("APP_"))
            .merge(Yaml::file(&secrets_file_path))
            .extract()
            .map_err(|err| ConfigError::Invalid(Box::new(err)))
    }
}
