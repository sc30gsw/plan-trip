pub mod domain;
pub mod error;
pub mod judge;
pub mod ranking;
pub mod repo;
pub mod routes;

use sqlx::PgPool;

pub use judge::FallbackJudge;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub judge: FallbackJudge,
}

pub fn app(state: AppState) -> axum::Router {
    routes::router(state)
}
