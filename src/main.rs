use std::{env, io, path::PathBuf};

use axum::{
    Router,
    body::{Body, HttpBody},
    extract::Path,
    http::StatusCode,
    response::IntoResponse,
    routing::{get, put},
};
use futures::StreamExt;
use tokio::{fs::File, io::AsyncWriteExt};
use tokio_util::io::ReaderStream;

#[tokio::main]
async fn main() {
    // build our application with a single route
    let app = Router::new()
        .route("/objects/{name}", get(handle_get))
        .route("/objects/{name}", put(handle_put));

    let addr = env::var("LISTEN_ADDRESS").unwrap();
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

/// GET /objects/:name
async fn handle_get(Path(name): Path<String>) -> impl IntoResponse {
    let root = env::var("STORAGE_ROOT").unwrap();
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

/// PUT /objects/:name
async fn handle_put(Path(name): Path<String>, body: Body) -> impl IntoResponse {
    let root = env::var("STORAGE_ROOT").unwrap();
    let path: PathBuf = [root.as_str(), "objects", &name].iter().collect();

    match File::create(path).await {
        Ok(mut file) => {
            let mut body_data_stream = body.into_data_stream();
            println!("body_data size: {:?}", body_data_stream.size_hint());

            while let Some(chunk_result) = body_data_stream.next().await {
                match chunk_result {
                    Ok(buf) => {
                        if let Err(e) = file.write_all(buf.to_vec().as_ref()).await {
                            println!("write_all error: {e}");
                            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                        }
                    }
                    Err(e) => {
                        println!("read body error: {e}");
                        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                    }
                }
            }

            StatusCode::OK.into_response()
        }
        Err(e) => {
            println!("create error: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
