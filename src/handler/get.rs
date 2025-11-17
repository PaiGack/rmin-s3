use std::{env, io, path::PathBuf};

use axum::{body::Body, extract::Path, http::StatusCode, response::IntoResponse};
use tokio::fs::File;
use tokio_util::io::ReaderStream;

/// GET /objects/:name
pub async fn handler(Path(name): Path<String>) -> impl IntoResponse {
    let root = env::var("STORAGE_ROOT").unwrap_or("/mnt".into());
    let path: PathBuf = [root.as_str(), "objects", &name].iter().collect();

    match File::open(path).await {
        Ok(file) => {
            // todo use stream copy file to response
            let file_stream = ReaderStream::new(file);
            (StatusCode::OK, Body::from_stream(file_stream)).into_response()
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            println!("not found: {e}");
            StatusCode::NOT_FOUND.into_response()
        }
        Err(e) => {
            println!("open error: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
