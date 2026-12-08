use std::{collections::HashMap, env, path::PathBuf};

use better_auth::plugins::oauth::OAuthProvider;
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

    pub oauth: OAuthConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub name: String,

    pub user: String,
    pub password: SecretString,

    pub host: String,
    pub port: u16,
}

pub type OAuthConfig = HashMap<Provider, ProviderConfig>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Google,
    Github,
    Discord,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProviderConfig {
    pub client_id: SecretString,
    pub client_secret: SecretString,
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

impl Provider {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Google => "google",
            Self::Github => "github",
            Self::Discord => "discord",
        }
    }

    pub fn constructor(self) -> fn(&str, &str) -> OAuthProvider {
        match self {
            Self::Google => OAuthProvider::google,
            Self::Github => OAuthProvider::github,
            Self::Discord => OAuthProvider::discord,
        }
    }
}
