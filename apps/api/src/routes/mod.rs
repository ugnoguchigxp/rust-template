use crate::{
    auth::{login, ACCESS_COOKIE, REFRESH_COOKIE},
    error::AppError,
    AppState,
};
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use axum_extra::extract::{
    cookie::{Cookie, SameSite},
    CookieJar,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct Health {
    pub status: String,
}
#[utoipa::path(get, path="/api/health", responses((status=200, body=Health)))]
pub async fn health() -> impl IntoResponse {
    Json(Health {
        status: "ok".into(),
    })
}
#[derive(Debug, Deserialize, ToSchema)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}
#[derive(Debug, Serialize, ToSchema)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub role: String,
}
fn user_response(u: &crate::db::User) -> UserResponse {
    UserResponse {
        id: u.id.clone(),
        email: u.email.clone(),
        display_name: u.display_name.clone(),
        role: u.role.clone(),
    }
}
fn cookie(name: &str, value: String, path: &str, state: &AppState) -> Cookie<'static> {
    Cookie::build((name.to_string(), value))
        .http_only(true)
        .secure(state.config.auth_cookie_secure)
        .same_site(
            match state
                .config
                .auth_cookie_same_site
                .to_ascii_lowercase()
                .as_str()
            {
                "strict" => SameSite::Strict,
                "none" => SameSite::None,
                _ => SameSite::Lax,
            },
        )
        .path(path.to_string())
        .build()
}
#[utoipa::path(post, path="/api/auth/login", request_body=LoginRequest, responses((status=200, body=UserResponse), (status=400), (status=401), (status=403)))]
pub async fn login_handler(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(body): Json<LoginRequest>,
) -> Result<impl IntoResponse, AppError> {
    if body.email.trim().is_empty() || body.email.len() > 254 {
        return Err(AppError::BadRequest(
            "email is required and must be at most 254 characters".into(),
        ));
    }
    if body.password.is_empty() || body.password.len() > 1024 {
        return Err(AppError::BadRequest(
            "password is required and must be at most 1024 characters".into(),
        ));
    }
    let (access, refresh, user) = login(
        &state.db,
        &state.config,
        &body.email.trim().to_ascii_lowercase(),
        &body.password,
    )
    .await?;
    Ok((
        jar.add(cookie(ACCESS_COOKIE, access, "/", &state))
            .add(cookie(REFRESH_COOKIE, refresh, "/api/auth", &state)),
        Json(user_response(&user)),
    ))
}
#[utoipa::path(post, path="/api/auth/refresh", responses((status=204), (status=401), (status=403)), security(("cookieAuth" = [])))]
pub async fn refresh_handler(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<impl IntoResponse, AppError> {
    let old = jar
        .get(REFRESH_COOKIE)
        .ok_or(AppError::Unauthorized)?
        .value()
        .to_string();
    let (new, user_id) = state
        .db
        .rotate_refresh(&old)
        .await?
        .ok_or(AppError::Unauthorized)?;
    let access = crate::auth::Claims {
        sub: user_id,
        exp: (chrono::Utc::now().timestamp() + 900) as usize,
        kind: "access".into(),
    };
    let token = jsonwebtoken::encode(
        &jsonwebtoken::Header::default(),
        &access,
        &jsonwebtoken::EncodingKey::from_secret(state.config.jwt_secret.as_bytes()),
    )
    .map_err(|e| AppError::Internal(e.into()))?;
    Ok((
        jar.add(cookie(ACCESS_COOKIE, token, "/", &state))
            .add(cookie(REFRESH_COOKIE, new, "/api/auth", &state)),
        StatusCode::NO_CONTENT,
    ))
}
#[utoipa::path(post, path="/api/auth/logout", responses((status=204), (status=401), (status=403)), security(("cookieAuth" = [])))]
pub async fn logout_handler(
    State(state): State<AppState>,
    jar: CookieJar,
) -> Result<impl IntoResponse, AppError> {
    if let Some(c) = jar.get(REFRESH_COOKIE) {
        state.db.revoke_refresh(c.value()).await?;
    }
    let access_remove = Cookie::build((ACCESS_COOKIE.to_string(), "".to_string()))
        .path("/")
        .build()
        .into_owned();
    let refresh_remove = Cookie::build((REFRESH_COOKIE.to_string(), "".to_string()))
        .path("/api/auth")
        .build()
        .into_owned();
    Ok((
        jar.remove(access_remove).remove(refresh_remove),
        StatusCode::NO_CONTENT,
    ))
}
#[utoipa::path(get, path="/api/auth/me", responses((status=200, body=UserResponse), (status=401)), security(("cookieAuth" = [])))]
pub async fn me_handler(
    State(state): State<AppState>,
    Extension(id): Extension<String>,
) -> Result<impl IntoResponse, AppError> {
    let user = state
        .db
        .find_user_by_id(&id)
        .await?
        .ok_or(AppError::Unauthorized)?;
    if user.is_active != 1 {
        return Err(AppError::Unauthorized);
    }
    Ok(Json(user_response(&user)))
}
#[utoipa::path(get, path="/api/protected/profile", responses((status=200, body=UserResponse), (status=401)), security(("cookieAuth" = [])))]
pub async fn profile_handler(
    State(state): State<AppState>,
    Extension(id): Extension<String>,
) -> Result<impl IntoResponse, AppError> {
    me_handler(State(state), Extension(id)).await
}
