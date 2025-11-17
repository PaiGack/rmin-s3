use std::time::Duration;

use axum::{
    Router,
    http::Response,
    routing::{get, put},
};

use tower_http::trace::{DefaultOnRequest, DefaultOnResponse, OnResponse, TraceLayer};
use tracing::{Level, Span};

mod get;
mod put;

pub fn routers() -> Router {
    Router::new()
        .route("/objects/{name}", get(get::handler))
        .route("/objects/{name}", put(put::handler))
        .layer(
            TraceLayer::new_for_http()
                .on_request(DefaultOnRequest::new().level(Level::DEBUG))
                .on_response(|response: &Response<_>, latency: Duration, span: &Span| {
                    let log_level = match response.status() {
                        status if status.is_success() => Level::INFO,
                        status if status.is_client_error() => Level::ERROR,
                        _ => Level::WARN,
                    };
                    DefaultOnResponse::new()
                        .level(log_level)
                        .on_response(response, latency, span);
                }),
        )
}
