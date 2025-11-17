use axum::{
    body::{Body, HttpBody},
    extract::Path,
    http::StatusCode,
    response::IntoResponse,
};
use futures::StreamExt;
use tokio::{fs::File, io::AsyncWriteExt};
use tracing::*;

use crate::config::STORAGE_CONFIG;

/// PUT /objects/:name
pub async fn handler(Path(name): Path<String>, body: Body) -> impl IntoResponse {
    let path = STORAGE_CONFIG.object_path(&name);
    match File::create(path).await {
        Ok(mut file) => {
            let mut body_data_stream = body.into_data_stream();
            info!("body_data size: {:?}", body_data_stream.size_hint());

            while let Some(chunk_result) = body_data_stream.next().await {
                match chunk_result {
                    Ok(buf) => {
                        if let Err(e) = file.write_all(buf.to_vec().as_ref()).await {
                            error!("write_all error: {e}");
                            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                        }
                    }
                    Err(e) => {
                        error!("read body error: {e}");
                        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
                    }
                }
            }

            StatusCode::OK.into_response()
        }
        Err(e) => {
            error!("create error: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}
