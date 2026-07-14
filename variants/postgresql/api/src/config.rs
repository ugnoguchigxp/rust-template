use anyhow::{bail, Result};
use axum::http::Uri;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    #[serde(default = "default_env")]
    pub rust_env: String,
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_database_url")]
    pub database_url: String,
    #[serde(default = "default_jwt_secret")]
    pub jwt_secret: String,
    #[serde(default = "default_app_url")]
    pub app_url: String,
    #[serde(default = "default_cors_origins")]
    pub cors_origins: String,
    #[serde(default)]
    pub auth_cookie_secure: bool,
    #[serde(default = "default_same_site")]
    pub auth_cookie_same_site: String,
    #[serde(default = "default_headers_mode")]
    pub security_headers_mode: String,
}

fn default_env() -> String {
    "development".into()
}
fn default_host() -> String {
    "127.0.0.1".into()
}
fn default_port() -> u16 {
    3000
}
fn default_database_url() -> String {
    "postgres://postgres:postgres@localhost:5432/rust_template".into()
}
fn default_jwt_secret() -> String {
    "rust-standard-dev-jwt-secret-change-this-for-production".into()
}
fn default_app_url() -> String {
    "http://localhost:5173".into()
}
fn default_cors_origins() -> String {
    "http://localhost:5173,http://127.0.0.1:5173".into()
}
fn default_same_site() -> String {
    "lax".into()
}
fn default_headers_mode() -> String {
    "auto".into()
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();
        let c = Self {
            rust_env: std::env::var("RUST_ENV").unwrap_or_else(|_| default_env()),
            host: std::env::var("HOST").unwrap_or_else(|_| default_host()),
            port: match std::env::var("PORT") {
                Ok(value) => value
                    .parse()
                    .map_err(|_| anyhow::anyhow!("PORT must be a valid number"))?,
                Err(_) => default_port(),
            },
            database_url: std::env::var("DATABASE_URL").unwrap_or_else(|_| default_database_url()),
            jwt_secret: std::env::var("JWT_SECRET").unwrap_or_else(|_| default_jwt_secret()),
            app_url: std::env::var("APP_URL").unwrap_or_else(|_| default_app_url()),
            cors_origins: std::env::var("CORS_ORIGINS").unwrap_or_else(|_| default_cors_origins()),
            auth_cookie_secure: match std::env::var("AUTH_COOKIE_SECURE") {
                Ok(value) => value
                    .parse()
                    .map_err(|_| anyhow::anyhow!("AUTH_COOKIE_SECURE must be true or false"))?,
                Err(_) => false,
            },
            auth_cookie_same_site: std::env::var("AUTH_COOKIE_SAME_SITE")
                .unwrap_or_else(|_| default_same_site()),
            security_headers_mode: std::env::var("SECURITY_HEADERS_MODE")
                .unwrap_or_else(|_| default_headers_mode()),
        };
        c.validate()?;
        Ok(c)
    }

    pub fn validate(&self) -> Result<()> {
        if !matches!(
            self.auth_cookie_same_site.to_ascii_lowercase().as_str(),
            "lax" | "strict" | "none"
        ) {
            bail!("AUTH_COOKIE_SAME_SITE must be lax, strict, or none")
        }
        if self.auth_cookie_same_site.eq_ignore_ascii_case("none") && !self.auth_cookie_secure {
            bail!("SameSite=None requires secure cookies")
        }
        if !matches!(
            self.security_headers_mode.to_ascii_lowercase().as_str(),
            "auto" | "strict" | "off"
        ) {
            bail!("SECURITY_HEADERS_MODE must be auto, strict, or off")
        }
        if self.rust_env.eq_ignore_ascii_case("production")
            && self.security_headers_mode.eq_ignore_ascii_case("off")
        {
            bail!("production cannot disable security headers")
        }
        if self.app_url.trim().is_empty()
            || !self
                .cors_origins
                .split(',')
                .any(|origin| origin.trim() == self.app_url)
        {
            bail!("APP_URL must be included in CORS_ORIGINS")
        }
        let origins: Vec<_> = self
            .cors_origins
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .collect();
        if origins.is_empty() {
            bail!("CORS_ORIGINS must contain at least one origin")
        }
        for origin in origins {
            let uri: Uri = origin
                .parse()
                .map_err(|_| anyhow::anyhow!("CORS_ORIGINS contains an invalid origin"))?;
            let path_invalid = !matches!(uri.path(), "" | "/");
            if uri.scheme().is_none()
                || uri.authority().is_none()
                || path_invalid
                || uri.query().is_some()
            {
                bail!("CORS_ORIGINS must contain absolute origins")
            }
        }
        if self.rust_env.eq_ignore_ascii_case("production")
            && (self.jwt_secret.len() < 32 || self.jwt_secret == default_jwt_secret())
        {
            bail!("production requires a strong JWT_SECRET")
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> Config {
        Config {
            rust_env: "development".into(),
            host: "127.0.0.1".into(),
            port: 3000,
            database_url: "postgres://postgres:postgres@localhost:5432/rust_template_test".into(),
            jwt_secret: default_jwt_secret(),
            app_url: default_app_url(),
            cors_origins: default_cors_origins(),
            auth_cookie_secure: false,
            auth_cookie_same_site: default_same_site(),
            security_headers_mode: default_headers_mode(),
        }
    }
    #[test]
    fn production_rejects_dev_secret() {
        let mut c = config();
        c.rust_env = "production".into();
        assert!(c.validate().is_err());
    }
    #[test]
    fn none_requires_secure_cookie() {
        let mut c = config();
        c.auth_cookie_same_site = "none".into();
        assert!(c.validate().is_err());
    }
}
