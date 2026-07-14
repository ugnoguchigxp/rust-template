use rust_template_postgresql_api::{app, config::Config, db, AppState};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    let cfg = Config::from_env()?;
    let db = db::connect(&cfg.database_url).await?;
    let arg = std::env::args().nth(1);
    if arg.as_deref() == Some("--seed-dev") {
        if cfg.rust_env.eq_ignore_ascii_case("production") {
            anyhow::bail!("--seed-dev is disabled in production");
        }
        db.upsert_admin("admin@example.com", "password").await?;
        println!("seeded admin@example.com for development");
        return Ok(());
    }
    if arg.as_deref() == Some("--create-admin") {
        let email =
            std::env::var("ADMIN_EMAIL").map_err(|_| anyhow::anyhow!("ADMIN_EMAIL is required"))?;
        let password = std::env::var("ADMIN_PASSWORD")
            .map_err(|_| anyhow::anyhow!("ADMIN_PASSWORD is required"))?;
        if password.len() < 12 {
            anyhow::bail!("ADMIN_PASSWORD must be at least 12 characters");
        }
        db.upsert_admin(&email, &password).await?;
        println!("created admin {email}");
        return Ok(());
    }
    if arg.as_deref() == Some("--migrate-only") {
        println!("migrations applied");
        return Ok(());
    }
    let addr = SocketAddr::new(cfg.host.parse()?, cfg.port);
    tracing::info!(%addr, "starting API");
    axum::serve(
        tokio::net::TcpListener::bind(addr).await?,
        app(AppState { db, config: cfg }),
    )
    .await?;
    Ok(())
}
