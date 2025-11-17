mod get;
mod put;

use axum::{
    Router,
    routing::{get, put},
};

use tower_http::trace::{self, TraceLayer};
use tracing::Level;

pub fn routers() -> Router {
    Router::new()
        .route("/objects/{name}", get(get::handler))
        .route("/objects/{name}", put(put::handler))
        .layer(
            TraceLayer::new_for_http()
                .on_request(trace::DefaultOnRequest::new().level(Level::INFO))
                .on_response(trace::DefaultOnResponse::new().level(Level::INFO)),
        )
}
