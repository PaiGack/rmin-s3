mod get;
mod put;

use axum::{
    Router,
    routing::{get, put},
};

pub fn routers() -> Router {
    Router::new()
        .route("/objects/{name}", get(get::handler))
        .route("/objects/{name}", put(put::handler))
}
