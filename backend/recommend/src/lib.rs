pub mod domain;
pub mod error;
pub mod ranking;
pub mod repo;
pub mod routes;

use sqlx::PgPool;

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
}

pub fn app(state: AppState) -> axum::Router {
    routes::router(state)
}
