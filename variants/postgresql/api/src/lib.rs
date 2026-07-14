pub mod config;
pub mod db;

mod auth;
mod error;
mod middleware;
mod openapi;
mod routes;

use axum::{
    http::{header, HeaderValue, Method},
    middleware as axum_middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use config::Config;
use db::Db;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use utoipa::OpenApi;

#[derive(Clone)]
pub struct AppState {
    pub db: Db,
    pub config: Config,
}

pub fn app(state: AppState) -> Router {
    let public = Router::new()
        .route("/api/health", get(routes::health))
        .route("/api/auth/login", post(routes::login_handler))
        .route("/api/auth/refresh", post(routes::refresh_handler))
        .route("/api/auth/logout", post(routes::logout_handler));
    let protected = Router::new()
        .route("/api/auth/me", get(routes::me_handler))
        .route("/api/protected/profile", get(routes::profile_handler))
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::auth::require_auth,
        ));
    let cors = CorsLayer::new()
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::CONTENT_TYPE, header::COOKIE, header::ORIGIN])
        .allow_origin(
            state
                .config
                .cors_origins
                .split(',')
                .filter_map(|s| s.trim().parse::<HeaderValue>().ok())
                .collect::<Vec<_>>(),
        )
        .allow_credentials(true);
    Router::new()
        .merge(public)
        .merge(protected)
        .route("/api/openapi.json", get(openapi_handler))
        .with_state(state.clone())
        .layer(axum_middleware::from_fn_with_state(
            state.clone(),
            middleware::security::csrf,
        ))
        .layer(cors)
        .layer(axum_middleware::from_fn_with_state(
            state,
            middleware::security::headers,
        ))
        .layer(TraceLayer::new_for_http())
}

async fn openapi_handler() -> impl IntoResponse {
    Json(openapi::ApiDoc::openapi())
}
