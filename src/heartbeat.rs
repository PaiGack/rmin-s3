use std::env;

use lapin::{BasicProperties, Connection, ConnectionProperties, options::*};
use tracing::*;

pub fn start_heartbeat() {
    debug!("Starting heartbeat");
    tokio::spawn(async move {
        let amqp_address = env::var("AMQP_ADDRESS").unwrap();
        let listen_address = env::var("LISTEN_ADDRESS").unwrap();

        let conn = Connection::connect(
            &amqp_address,
            ConnectionProperties::default().with_connection_name("client".into()),
        )
        .await
        .unwrap();

        let channel = conn.create_channel().await.unwrap();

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
