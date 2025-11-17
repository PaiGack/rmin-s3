use std::io;

use axum::{body::Body, extract::Path, http::StatusCode, response::IntoResponse};
use tokio::fs::File;
use tokio_util::io::ReaderStream;
use tracing::*;

use crate::config::STORAGE_CONFIG;

/// GET /objects/:name
pub async fn handler(Path(name): Path<String>) -> impl IntoResponse {
    let path = STORAGE_CONFIG.object_path(&name);
    match File::open(path).await {
        Ok(file) => {
            // use stream copy file to response
            let file_stream = ReaderStream::new(file);
            (StatusCode::OK, Body::from_stream(file_stream)).into_response()
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            warn!("not found: {e}");
            StatusCode::NOT_FOUND.into_response()
        }
        Err(e) => {
            error!("open error: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
