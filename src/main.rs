use std::env;

use axum::serve;
use tokio::net::TcpListener;

mod handler;

#[tokio::main]
async fn main() {
    let addr = env::var("LISTEN_ADDRESS").unwrap();
    let listener = TcpListener::bind(addr).await.unwrap();
    serve(listener, handler::routers()).await.unwrap();
}
