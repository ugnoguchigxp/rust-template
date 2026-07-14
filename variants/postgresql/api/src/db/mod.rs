use anyhow::Result;
use chrono::Utc;
use sqlx::{postgres::PgPoolOptions, PgPool};
use uuid::Uuid;

#[derive(Clone)]
pub struct Db {
    pub pool: PgPool,
}
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct User {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub display_name: String,
    pub role: String,
    pub is_active: bool,
}

pub async fn connect(url: &str) -> Result<Db> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(url)
        .await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    Ok(Db { pool })
}

impl Db {
    pub async fn upsert_admin(&self, email: &str, password: &str) -> Result<(), sqlx::Error> {
        let hash = crate::auth::hash_password(password)
            .map_err(|e| sqlx::Error::Protocol(e.to_string()))?;
        let now = Utc::now().timestamp();
        sqlx::query("INSERT INTO users (id,email,password_hash,display_name,role,is_active,created_at,updated_at) VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT(email) DO UPDATE SET password_hash=EXCLUDED.password_hash,is_active=TRUE,updated_at=EXCLUDED.updated_at")
            .bind(Uuid::new_v4().to_string()).bind(email).bind(hash).bind("Admin").bind("admin").bind(true).bind(now).bind(now).execute(&self.pool).await.map(|_| ())
    }
    pub async fn find_user(&self, email: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as(
            "SELECT id,email,password_hash,display_name,role,is_active FROM users WHERE email=$1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await
    }
    pub async fn find_user_by_id(&self, id: &str) -> Result<Option<User>, sqlx::Error> {
        sqlx::query_as(
            "SELECT id,email,password_hash,display_name,role,is_active FROM users WHERE id=$1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
    }
    pub async fn touch_login(&self, id: &str) -> Result<(), sqlx::Error> {
        sqlx::query("UPDATE users SET last_login_at=$1,updated_at=$2 WHERE id=$3")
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
        sqlx::query("INSERT INTO refresh_tokens (id,token_hash,user_id,expires_at,created_at) VALUES ($1,$2,$3,$4,$5)").bind(Uuid::new_v4().to_string()).bind(hash(token)).bind(user_id).bind(expires).bind(Utc::now().timestamp()).execute(&self.pool).await.map(|_| ())
    }
    pub async fn rotate_refresh(
        &self,
        token: &str,
    ) -> Result<Option<(String, String)>, sqlx::Error> {
        let mut tx = self.pool.begin().await?;
        let old = hash(token);
        let row: Option<(String,String)> = sqlx::query_as("SELECT refresh_tokens.id,refresh_tokens.user_id FROM refresh_tokens JOIN users ON users.id=refresh_tokens.user_id WHERE refresh_tokens.token_hash=$1 AND refresh_tokens.expires_at>$2 AND users.is_active=TRUE FOR UPDATE")
            .bind(&old).bind(Utc::now().timestamp()).fetch_optional(&mut *tx).await?;
        if let Some((id, user)) = row {
            let deleted = sqlx::query("DELETE FROM refresh_tokens WHERE id=$1 AND token_hash=$2")
                .bind(id)
                .bind(&old)
                .execute(&mut *tx)
                .await?;
            if deleted.rows_affected() != 1 {
                tx.rollback().await?;
                return Ok(None);
            }
            let new = Uuid::new_v4().to_string();
            sqlx::query("INSERT INTO refresh_tokens (id,token_hash,user_id,expires_at,created_at) VALUES ($1,$2,$3,$4,$5)").bind(Uuid::new_v4().to_string()).bind(hash(&new)).bind(&user).bind(Utc::now().timestamp()+30*24*3600).bind(Utc::now().timestamp()).execute(&mut *tx).await?;
            tx.commit().await?;
            Ok(Some((new, user)))
        } else {
            tx.rollback().await?;
            Ok(None)
        }
    }
    pub async fn revoke_refresh(&self, token: &str) -> Result<(), sqlx::Error> {
        sqlx::query("DELETE FROM refresh_tokens WHERE token_hash=$1")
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
