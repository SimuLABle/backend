use std::{
    collections::HashMap,
    env,
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
};

use better_auth::plugins::oauth::OAuthProvider;
use figment::{
    Figment,
    providers::{Env, Format, Serialized, Yaml},
};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};

use crate::error::ConfigError;

static CONFIG_LOADED: AtomicBool = AtomicBool::new(false);

const SECRET_DIR_VAR: &str = "SECRET_DIR";
const SECRET_FILE_NAME: &str = ".secrets.yaml";

/// This configuration struct is here to handle all the parameters that will be set once and never touched again, therefore, dropped later.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitConfig {
    pub base_url: String,

    pub binding_addr: String,
    pub port: u16,

    pub https: bool,

    pub frontend_origin: String,
    pub engine_service_origin: String,
}

/// This configuration struct holds every secrets or sensitive informations that MIGHT be used in the future.
/// It can only be loaded once for security purpose but the fields could be changed through API endpoints.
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

impl InitConfig {
    pub fn load() -> Result<Self, ConfigError> {
        Figment::from(Serialized::defaults(InitConfig::default()))
            .merge(Env::raw())
            .extract()
            .map_err(|err| ConfigError::Invalid(Box::new(err)))
    }
}

impl Default for InitConfig {
    fn default() -> InitConfig {
        InitConfig {
            base_url: "http://127.0.0.1:3000".to_owned(),

            binding_addr: "127.0.0.1".to_owned(),
            port: 3000,
            https: false,

            frontend_origin: "http://127.0.0.1:4200".to_owned(),
            engine_service_origin: "http://127.0.0.1:3001".to_owned(),
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Option<Self>, ConfigError> {
        if CONFIG_LOADED.swap(true, Ordering::AcqRel) {
            return Ok(None);
        }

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
