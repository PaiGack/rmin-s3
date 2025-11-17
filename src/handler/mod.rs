mod get;
mod put;

use axum::{
    Router,
    routing::{get, put},
};

use tower_http::trace::{self, OnResponse, TraceLayer};
use tracing::Level;

pub fn routers() -> Router {
    Router::new()
        .route("/objects/{name}", get(get::handler))
        .route("/objects/{name}", put(put::handler))
        .layer(
            TraceLayer::new_for_http()
                .on_request(trace::DefaultOnRequest::new().level(Level::DEBUG))
                .on_response(
                    |response: &axum::http::Response<_>,
                     latency: std::time::Duration,
                     span: &tracing::Span| {
                        let log_level = match response.status() {
                            status if status.is_success() => Level::INFO,
                            status if status.is_client_error() => Level::ERROR,
                            _ => Level::WARN,
                        };
                        trace::DefaultOnResponse::new()
                            .level(log_level)
                            .on_response(response, latency, span);
                    },
                ),
        )
}
