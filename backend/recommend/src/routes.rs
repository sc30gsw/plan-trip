use axum::{
    Json, Router,
    extract::{State, rejection::JsonRejection},
    routing::{get, post},
};

use crate::{
    AppState,
    domain::{Preferences, RecommendationsResponse},
    error::AppError,
    ranking::rank,
    repo,
};

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/api/recommendations", post(recommend))
        .with_state(state)
}

async fn recommend(
    State(state): State<AppState>,
    body: Result<Json<Preferences>, JsonRejection>,
) -> Result<Json<RecommendationsResponse>, AppError> {
    let Json(prefs) = body.map_err(|e| AppError::BadRequest(e.body_text()))?;
    prefs.validate().map_err(AppError::BadRequest)?;

    let candidates = repo::find_candidates(&state.db, prefs.area.trim(), prefs.budget).await?;
    let judged = state.judge.judge(&prefs, &candidates).await?;
    let recommendations = rank(
        candidates,
        &judged.judgments,
        judged.judged_by,
        prefs.limit(),
    );

    Ok(Json(RecommendationsResponse { recommendations }))
}
