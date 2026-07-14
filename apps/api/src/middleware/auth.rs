use crate::{
    auth::{verify_access, ACCESS_COOKIE},
    error::AppError,
    AppState,
};
use axum::{
    extract::{Request, State},
    middleware::Next,
    response::Response,
};
use axum_extra::extract::CookieJar;
pub async fn require_auth(
    State(state): State<AppState>,
    jar: CookieJar,
    mut req: Request,
    next: Next,
) -> Result<Response, AppError> {
    let cookie = jar.get(ACCESS_COOKIE).ok_or(AppError::Unauthorized)?;
    let id = verify_access(&state.config, cookie.value())?;
    let user = state
        .db
        .find_user_by_id(&id)
        .await
        .map_err(AppError::Database)?
        .ok_or(AppError::Unauthorized)?;
    if user.is_active != 1 {
        return Err(AppError::Unauthorized);
    }
    req.extensions_mut().insert(id);
    Ok(next.run(req).await)
}
