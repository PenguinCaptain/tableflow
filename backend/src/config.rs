use serde::Deserialize;
use std::{env, fs};

fn default_internal_auth_enabled() -> bool { true }
fn default_log_level() -> String { "info".to_string() }

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    #[serde(default = "default_internal_auth_enabled")]
    pub internal_auth_enabled: bool,
    #[serde(default = "default_log_level")]
    pub log_level: String,
}

#[derive(Debug, Clone)]
pub struct EnvVars {
    pub database_url: String,
    pub internal_auth_secret: String,
}

impl EnvVars {
    pub fn from_env() -> Result<Self, Box<dyn std::error::Error>> {
        dotenvy::dotenv().ok();
        dotenvy::from_filename_override("../.env").ok();

        let database_url = env::var("DATABASE_URL")?;
        let internal_auth_secret = env::var("INTERNAL_AUTH_SECRET")?;

        Ok(Self {
            database_url,
            internal_auth_secret,
        })
    }
}

impl Config {
    pub fn read() -> Result<Self, Box<dyn std::error::Error>> {
        let cfg = fs::read_to_string("config.toml").ok();
        let cfg: Config = toml::from_str(cfg.unwrap().as_str())?; // TODO: handle error
        Ok(cfg)
    }

    pub fn server_addr(&self) -> String { format!("{}:{}", self.host, self.port) }
}