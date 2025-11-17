use axum;
use tokio::net::TcpListener;
use tracing::level_filters::LevelFilter;
use tracing::*;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

mod config;
mod handler;
mod heartbeat;
mod mq_con_pool;

#[tokio::main]
async fn main() {
    config::init();
    mq_con_pool::init();

    tracing_subscriber::registry()
        .with(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .with(
            tracing_subscriber::fmt::layer()
                .with_file(true)
                .with_line_number(true)
                .with_thread_ids(true)
                .with_thread_names(true)
                .with_target(true),
        )
        .init();

    heartbeat::start_heartbeat();

    let addr = config::app_config().listen_address.clone();
    info!("listening on {}", addr);
    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, handler::routers()).await.unwrap();
}
