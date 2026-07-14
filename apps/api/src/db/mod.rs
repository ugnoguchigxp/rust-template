use anyhow::Result;
use chrono::Utc;
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};
use std::{str::FromStr, time::Duration};
use uuid::Uuid;

#[derive(Clone)]
pub struct Db {
    pub pool: SqlitePool,
}
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub display_name: String,
    pub role: String,
    pub is_active: i64,
}

pub async fn connect(url: &str) -> Result<Db> {
    if let Some(path) = url.strip_prefix("sqlite:") {
        if path != ":memory:" {
            if let Some(parent) = std::path::Path::new(path).parent() {
                std::fs::create_dir_all(parent)?;
            }
        }
    }
    let mut options = SqliteConnectOptions::from_str(url)?
        .create_if_missing(true)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    if !url.contains(":memory:") {
        options = options.journal_mode(SqliteJournalMode::Wal);
    }
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(Db { pool })
}

impl Db {
    pub async fn upsert_admin(&self, email: &str, password: &str) -> Result<(), sqlx::Error> {
        let hash = crate::auth::hash_password(password)
            .map_err(|e| sqlx::Error::Protocol(e.to_string()))?;
        let now = Utc::now().timestamp();
        sqlx::query("INSERT INTO users (id,email,password_hash,display_name,role,is_active,created_at,updated_at) VALUES (?,?,?,?,?,?,?,?) ON CONFLICT(email) DO UPDATE SET password_hash=excluded.password_hash,is_active=1,updated_at=excluded.updated_at").bind(Uuid::new_v4().to_string()).bind(email).bind(hash).bind("Admin").bind("admin").bind(1).bind(now).bind(now).execute(&self.pool).await.map(|_| ())
    }
    pub async fn find_user(&self, email: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as(
            "SELECT id,email,password_hash,display_name,role,is_active FROM users WHERE email=?",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
    }
    pub async fn find_user_by_id(&self, id: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as(
            "SELECT id,email,password_hash,display_name,role,is_active FROM users WHERE id=?",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }
    pub async fn touch_login(&self, id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE users SET last_login_at=?,updated_at=? WHERE id=?")
            .bind(Utc::now().timestamp())
            .bind(Utc::now().timestamp())
            .bind(id)
            .execute(&self.pool)
            .await
            .map(|_| ())
    }
    pub async fn insert_refresh(
        &self,
        token: &str,
        user_id: &str,
        expires: i64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO refresh_tokens (id,token_hash,user_id,expires_at,created_at) VALUES (?,?,?,?,?)").bind(Uuid::new_v4().to_string()).bind(hash(token)).bind(user_id).bind(expires).bind(Utc::now().timestamp()).execute(&self.pool).await.map(|_| ())
    }
    pub async fn rotate_refresh(
        &self,
        token: &str,
    ) -> Result<Option<(String, String)>, sqlx::Error> {
        let old = hash(token);
        let mut tx = self.pool.begin().await?;
        let row: Option<(String, String)> = sqlx::query_as("SELECT refresh_tokens.id,refresh_tokens.user_id FROM refresh_tokens JOIN users ON users.id=refresh_tokens.user_id WHERE refresh_tokens.token_hash=? AND refresh_tokens.expires_at>? AND users.is_active=1")
            .bind(&old).bind(Utc::now().timestamp()).fetch_optional(&mut *tx).await?;
        if let Some((id, user)) = row {
            let deleted = sqlx::query("DELETE FROM refresh_tokens WHERE id=? AND token_hash=?")
                .bind(id)
                .bind(&old)
                .execute(&mut *tx)
                .await?;
            if deleted.rows_affected() != 1 {
                tx.rollback().await?;
                return Ok(None);
            }
            let new = Uuid::new_v4().to_string();
            sqlx::query("INSERT INTO refresh_tokens (id,token_hash,user_id,expires_at,created_at) VALUES (?,?,?,?,?)")
                .bind(Uuid::new_v4().to_string()).bind(hash(&new)).bind(&user)
                .bind(Utc::now().timestamp() + 30 * 24 * 3600).bind(Utc::now().timestamp())
                .execute(&mut *tx).await?;
            tx.commit().await?;
            Ok(Some((new, user)))
        } else {
            Ok(None)
        }
    }
    pub async fn revoke_refresh(&self, token: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM refresh_tokens WHERE token_hash=?")
            .bind(hash(token))
            .execute(&self.pool)
            .await
            .map(|_| ())
    }
}
fn hash(value: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(value.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn inactive_users_cannot_rotate_refresh_tokens() {
        let path = format!("/tmp/rust-template-test-{}.db", Uuid::new_v4());
        let url = format!("sqlite:{path}");
        let db = connect(&url).await.unwrap();
        db.upsert_admin("test@example.com", "a-long-test-password")
            .await
            .unwrap();
        let user = db.find_user("test@example.com").await.unwrap().unwrap();
        db.insert_refresh("refresh-token", &user.id, Utc::now().timestamp() + 3600)
            .await
            .unwrap();
        sqlx::query("UPDATE users SET is_active=0 WHERE id=?")
            .bind(&user.id)
            .execute(&db.pool)
            .await
            .unwrap();
        assert!(db.rotate_refresh("refresh-token").await.unwrap().is_none());
        let _ = std::fs::remove_file(path);
    }
}
