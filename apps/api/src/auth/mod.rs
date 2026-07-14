use crate::{
    config::Config,
    db::{Db, User},
    error::AppError,
};
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use rand_core::OsRng;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const ACCESS_COOKIE: &str = "access_token";
pub const REFRESH_COOKIE: &str = "refresh_token";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: usize,
    pub kind: String,
}
pub fn hash_password(value: &str) -> anyhow::Result<String> {
    Argon2::default()
        .hash_password(value.as_bytes(), &SaltString::generate(&mut OsRng))
        .map(|h| h.to_string())
        .map_err(|e| anyhow::anyhow!(e.to_string()))
}
pub fn verify_password(hash: &str, value: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| {
            Argon2::default()
                .verify_password(value.as_bytes(), &h)
                .is_ok()
        })
        .unwrap_or(false)
}
fn access_token(cfg: &Config, user: &User) -> anyhow::Result<String> {
    let claims = Claims {
        sub: user.id.clone(),
        exp: (Utc::now().timestamp() + 900) as usize,
        kind: "access".into(),
    };
    Ok(encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(cfg.jwt_secret.as_bytes()),
    )?)
}
pub fn verify_access(cfg: &Config, token: &str) -> Result<String, AppError> {
    let data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(cfg.jwt_secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|_| AppError::Unauthorized)?;
    if data.claims.kind != "access" {
        return Err(AppError::Unauthorized);
    }
    Ok(data.claims.sub)
}
pub async fn login(
    db: &Db,
    cfg: &Config,
    email: &str,
    password: &str,
) -> Result<(String, String, User), AppError> {
    let user = db.find_user(email).await?;
    let Some(user) = user else {
        let _ = hash_password(password);
        return Err(AppError::Unauthorized);
    };
    if user.is_active != 1 || !verify_password(&user.password_hash, password) {
        return Err(AppError::Unauthorized);
    };
    db.touch_login(&user.id).await?;
    let refresh = Uuid::new_v4().to_string();
    db.insert_refresh(&refresh, &user.id, Utc::now().timestamp() + 30 * 24 * 3600)
        .await?;
    Ok((
        access_token(cfg, &user).map_err(AppError::Internal)?,
        refresh,
        user,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn password_roundtrip() {
        let h = hash_password("secret").unwrap();
        assert!(verify_password(&h, "secret"));
        assert!(!verify_password(&h, "wrong"));
    }
}
