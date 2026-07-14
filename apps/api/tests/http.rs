use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use rust_template_api::{app, config::Config, db, AppState};
use tower::ServiceExt;
use uuid::Uuid;

fn config(database_url: String) -> Config {
    Config {
        rust_env: "test".into(),
        host: "127.0.0.1".into(),
        port: 3000,
        database_url,
        jwt_secret: "test-secret-that-is-long-enough-for-the-suite".into(),
        app_url: "http://localhost:5173".into(),
        cors_origins: "http://localhost:5173,http://127.0.0.1:5173".into(),
        auth_cookie_secure: false,
        auth_cookie_same_site: "lax".into(),
        security_headers_mode: "strict".into(),
    }
}

#[tokio::test]
async fn health_and_protected_routes_have_expected_boundaries() {
    let url = format!("sqlite:/tmp/rust-template-http-{}.db", Uuid::new_v4());
    let db = db::connect(&url).await.unwrap();
    let router = app(AppState {
        db,
        config: config(url.clone()),
    });

    let health = router
        .clone()
        .oneshot(Request::get("/api/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(health.status(), StatusCode::OK);
    assert_eq!(
        health.headers().get("x-content-type-options").unwrap(),
        "nosniff"
    );

    let protected = router
        .oneshot(
            Request::get("/api/protected/profile")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(protected.status(), StatusCode::UNAUTHORIZED);
    let _ = std::fs::remove_file(url.strip_prefix("sqlite:").unwrap());
}
