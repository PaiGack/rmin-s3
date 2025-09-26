use std::env;

use axum::{
    Router,
    routing::{get, put},
};

mod handler;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new()
        .route("/objects/{name}", get(handler::get::handler))
        .route("/objects/{name}", put(handler::put::handler));

    let addr = env::var("LISTEN_ADDRESS").unwrap();
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
