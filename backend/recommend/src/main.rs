use std::sync::Arc;

use anyhow::Context;
use recommend::{
    AppState, FallbackJudge,
    judge::{JevConfig, JevJudge, Judge, RuleJudge},
};
use sqlx::postgres::PgPoolOptions;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let database_url = std::env::var("DATABASE_URL").context("DATABASE_URL is not set")?;
    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .context("failed to connect to database")?;
    sqlx::migrate!()
        .run(&db)
        .await
        .context("failed to run migrations")?;

    let primary: Option<Arc<dyn Judge>> = match JevConfig::from_env() {
        Some(cfg) => {
            tracing::info!(model = %cfg.model, "using Jev judge");
            Some(Arc::new(JevJudge::new(cfg)?))
        }
        None => {
            tracing::info!("JEV_API_KEY not set, using rule-based judge only");
            None
        }
    };
    let judge = FallbackJudge::new(primary, Arc::new(RuleJudge));

    // TODO: 画面側のオリジンが決まったら CORS を絞る
    let app = recommend::app(AppState { db, judge })
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "0.0.0.0:8080".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!(%addr, "listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
