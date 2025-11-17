use std::{
    env,
    path::PathBuf,
    sync::{Once, OnceLock},
};

use dotenvy::dotenv;

static INIT: Once = Once::new();

static STORAGE_CONFIG: OnceLock<StorageConfig> = OnceLock::new();

pub fn storage_config() -> &'static StorageConfig {
    STORAGE_CONFIG.get().unwrap()
}

static APP_CONFIG: OnceLock<AppConfig> = OnceLock::new();

pub fn app_config() -> &'static AppConfig {
    APP_CONFIG.get().unwrap()
}

pub fn init() {
    INIT.call_once(|| {
        dotenv().ok();

        APP_CONFIG.set(AppConfig::new()).unwrap();
        STORAGE_CONFIG.set(StorageConfig::new()).unwrap();
    });
}

#[derive(Debug)]
pub struct AppConfig {
    pub listen_address: String,
    pub amqp_address: String,
    pub log_level: String,
}

impl AppConfig {
    pub fn new() -> Self {
        Self {
            listen_address: env::var("LISTEN_ADDRESS").unwrap_or("0.0.0.0:20001".into()),
            amqp_address: env::var("AMQP_ADDRESS").unwrap_or("amqp://127.0.0.1:5672".into()),
            log_level: env::var("RUST_LOG").unwrap_or("info".into()),
        }
    }
}

#[derive(Debug)]
pub struct StorageConfig {
    root: String,
}

impl StorageConfig {
    fn new() -> Self {
        Self {
            root: env::var("STORAGE_ROOT").unwrap_or("/mnt".into()),
        }
    }

    pub fn object_path(&self, name: &str) -> PathBuf {
        [self.root.as_str(), "objects", name].iter().collect()
    }
}
