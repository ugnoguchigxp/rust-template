use crate::{error::ErrorBody, AppState};
use axum::{
    extract::Request,
    extract::State,
    http::{header, HeaderValue},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
pub async fn headers(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let mut response = next.run(req).await;
    if state
        .config
        .security_headers_mode
        .eq_ignore_ascii_case("off")
    {
        return response;
    }
    let h = response.headers_mut();
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert("x-frame-options", HeaderValue::from_static("DENY"));
    h.insert(
        "referrer-policy",
        HeaderValue::from_static("strict-origin-when-cross-origin"),
    );
    h.insert(
        "content-security-policy",
        HeaderValue::from_static(
            "default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self'",
        ),
    );
    response
}
pub async fn csrf(State(state): State<AppState>, req: Request, next: Next) -> Response {
    if matches!(
        *req.method(),
        axum::http::Method::POST
            | axum::http::Method::PUT
            | axum::http::Method::PATCH
            | axum::http::Method::DELETE
    ) {
        let allowed = state
            .config
            .cors_origins
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let origin = req
            .headers()
            .get(header::ORIGIN)
            .and_then(|v| v.to_str().ok());
        let referer_origin = req
            .headers()
            .get(header::REFERER)
            .and_then(|v| v.to_str().ok())
            .map(|v| v.split('/').take(3).collect::<Vec<_>>().join("/"));
        if !allowed.clone().any(|candidate| {
            Some(candidate) == origin || Some(candidate) == referer_origin.as_deref()
        }) {
            return (
                axum::http::StatusCode::FORBIDDEN,
                Json(ErrorBody {
                    error: "forbidden".into(),
                    message: "csrf validation failed".into(),
                }),
            )
                .into_response();
        }
    }
    next.run(req).await
}
