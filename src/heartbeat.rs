use std::env;

use lapin::{
    BasicProperties, Connection, ConnectionProperties, ExchangeKind, options::*, types::FieldTable,
};
use tracing::*;

pub fn start_heartbeat() {
    debug!("Starting heartbeat");
    tokio::spawn(async move {
        let amqp_address = env::var("AMQP_ADDRESS").unwrap();
        let listen_address = env::var("LISTEN_ADDRESS").unwrap();

        // connect to rabbitmq
        let conn = Connection::connect(&amqp_address, ConnectionProperties::default())
            .await
            .unwrap();

        let channel = conn.create_channel().await.unwrap();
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
