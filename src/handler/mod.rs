mod get;
mod put;

use std::time::Duration;

use axum::{
    Router,
    body::Bytes,
    extract::MatchedPath,
    http::{HeaderMap, Request},
    response::Response,
    routing::{get, put},
};

use tower_http::{
    classify::ServerErrorsFailureClass,
    trace::{self, TraceLayer},
};
use tracing::{Level, Span, info_span, trace};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn routers() -> Router {
    // let trace_layer = TraceLayer::new_for_http()
    //     .make_span_with(
    //         trace::DefaultMakeSpan::new()
    //             .level(Level::INFO)
    //             .include_headers(true),
    //     )
    //     .on_request(trace::DefaultOnRequest::new().level(Level::INFO))
    //     .on_response(trace::DefaultOnResponse::new().level(Level::INFO));

    Router::new()
        .route("/objects/{name}", get(get::handler))
        .route("/objects/{name}", put(put::handler))
        .layer(
            TraceLayer::new_for_http()
                // .make_span_with(|request: &Request<_>| {
                //     // // Log the matched route's path (with placeholders not filled in).
                //     // // Use request.uri() or OriginalUri if you want the real path.
                //     // let matched_path = request
                //     //     .extensions()
                //     //     .get::<MatchedPath>()
                //     //     .map(MatchedPath::as_str);
                //     info_span!(
                //         "http_request",
                //         // method = ?request.method(),
                //         // matched_path,
                //         trace_id = "123",
                //     )
                // })
                // .on_request(|_request: &Request<_>, _span: &Span| {
                //     // You can use `_span.record("some_other_field", value)` in one of these
                //     // closures to attach a value to the initially empty field in the info_span
                //     // created above.
                // })
                // .on_response(|_response: &Response, _latency: Duration, _span: &Span| {
                //     // ...
                // })
                // .on_body_chunk(|_chunk: &Bytes, _latency: Duration, _span: &Span| {
                //     // ...
                // })
                // .on_eos(
                //     |_trailers: Option<&HeaderMap>, _stream_duration: Duration, _span: &Span| {
                //         // ...
                //     },
                // )
                // .on_failure(
                //     |_error: ServerErrorsFailureClass, _latency: Duration, _span: &Span| {
                //         // ...
                //     },
                // ),
                .on_request(trace::DefaultOnRequest::new().level(Level::INFO))
                .on_response(trace::DefaultOnResponse::new().level(Level::INFO)),
        )
}
