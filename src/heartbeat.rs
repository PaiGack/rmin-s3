use lapin::{BasicProperties, ExchangeKind, options::*, types::FieldTable};
use tracing::*;

use crate::config;
use crate::mq_con_pool;

pub fn start_heartbeat() {
    debug!("Starting heartbeat");
    tokio::spawn(async move {
        let listen_address = config::app_config().listen_address.clone();

        let channel = mq_con_pool::mq_conn_channel().await;
        // enable publish confirm
        channel
            .confirm_select(ConfirmSelectOptions::default())
            .await
            .unwrap();

        // define fanout exchange
        channel
            .exchange_declare(
                "apiServers",
                ExchangeKind::Fanout,
                ExchangeDeclareOptions {
                    durable: true,
                    ..Default::default()
                },
                FieldTable::default(),
            )
            .await
            .unwrap();

        loop {
            let confirm = channel
                .basic_publish(
                    "apiServers".into(),
                    "".into(),
                    BasicPublishOptions::default(),
                    listen_address.as_bytes(),
                    BasicProperties::default(),
                )
                .await
                .unwrap()
                .await
                .unwrap();
            if confirm.is_ack() {
                info!("Message published");
            } else {
                error!("Message not published");
            }

            tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        }
    });
}
