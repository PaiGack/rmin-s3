use std::sync::{Once, OnceLock};

use deadpool_lapin::{Config, Pool, Runtime};
use lapin::Channel;

use crate::config;

static INIT: Once = Once::new();

static MQ_CONN_POOL: OnceLock<Pool> = OnceLock::new();

pub async fn mq_conn_channel() -> Channel {
    let connection = MQ_CONN_POOL.get().unwrap().get().await.unwrap();
    connection.create_channel().await.unwrap()
}

pub fn init() {
    INIT.call_once(|| {
        let mut cfg = Config::default();

        cfg.url = Some(config::app_config().amqp_address.clone());
        let pool = cfg.create_pool(Some(Runtime::Tokio1)).unwrap();

        MQ_CONN_POOL.set(pool).unwrap();
    });
}
