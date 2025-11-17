use std::{env, path::PathBuf, sync::Once};

use dotenvy::dotenv;

static INIT: Once = Once::new();

pub fn init() {
    INIT.call_once(|| {
        dotenv().ok();
    });
}

pub struct StorageConfig {
    root: String,
}

impl StorageConfig {
    fn new() -> Self {
        init();
        Self {
            root: env::var("STORAGE_ROOT").unwrap_or("/mnt".into()),
        }
    }

    pub fn object_path(&self, name: &str) -> PathBuf {
        [self.root.as_str(), "objects", name].iter().collect()
    }
}

// global variable
lazy_static::lazy_static! {
    pub static ref STORAGE_CONFIG: StorageConfig = StorageConfig::new();
}
