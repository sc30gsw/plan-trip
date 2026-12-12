use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection},
    },
    routing::{get, post},
};
use serde::Deserialize;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use crate::{
    AppState,
    domain::{
        AreaSummary, ErrorBody, Preferences, Recommendation, RecommendationsResponse, Spot,
        TagSummary,
    },
    error::AppError,
    ranking::rank,
    repo,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "plan-trip recommend API", version = "0.1.0"),
    paths(recommend, list_areas, list_tags, get_spot),
    components(schemas(
        Preferences,
        Recommendation,
        RecommendationsResponse,
        Spot,
        AreaSummary,
        TagSummary,
        ErrorBody
    ))
)]
pub struct ApiDoc;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route(
            "/api/openapi.json",
            get(|| async { Json(ApiDoc::openapi()) }),
        )
        .route("/api/recommendations", post(recommend))
        .route("/api/areas", get(list_areas))
        .route("/api/tags", get(list_tags))
        .route("/api/spots/{id}", get(get_spot))
        .with_state(state)
}

/// 希望に合うスポットをおすすめ順に返す。
#[utoipa::path(
    post,
    path = "/api/recommendations",
    request_body = Preferences,
    responses(
        (status = 200, body = RecommendationsResponse),
        (status = 400, body = ErrorBody),
    )
)]
async fn recommend(
    State(state): State<AppState>,
    body: Result<Json<Preferences>, JsonRejection>,
) -> Result<Json<RecommendationsResponse>, AppError> {
    let Json(prefs) = body.map_err(|e| AppError::BadRequest(e.body_text()))?;
    prefs.validate().map_err(AppError::BadRequest)?;

    let candidates = repo::find_candidates(&state.db, prefs.area.trim(), prefs.budget).await?;
    let recommendations = rank(&prefs, candidates);

    Ok(Json(RecommendationsResponse { recommendations }))
}

/// 選択できるエリアの一覧（スポット数の多い順）。
#[utoipa::path(get, path = "/api/areas", responses((status = 200, body = Vec<AreaSummary>)))]
async fn list_areas(State(state): State<AppState>) -> Result<Json<Vec<AreaSummary>>, AppError> {
    Ok(Json(repo::list_areas(&state.db).await?))
}

#[derive(Debug, Deserialize, IntoParams)]
struct TagsQuery {
    /// 指定するとそのエリアのタグだけを返す
    area: Option<String>,
}

/// 興味タグとして選べる値の一覧（スポット数の多い順）。
#[utoipa::path(
    get,
    path = "/api/tags",
    params(TagsQuery),
    responses((status = 200, body = Vec<TagSummary>))
)]
async fn list_tags(
    State(state): State<AppState>,
    Query(q): Query<TagsQuery>,
) -> Result<Json<Vec<TagSummary>>, AppError> {
    let area = q.area.as_deref().map(str::trim).filter(|a| !a.is_empty());
    Ok(Json(repo::list_tags(&state.db, area).await?))
}

/// スポットの詳細。
#[utoipa::path(
    get,
    path = "/api/spots/{id}",
    params(("id" = Uuid, Path, description = "スポットID")),
    responses(
        (status = 200, body = Spot),
        (status = 400, body = ErrorBody),
        (status = 404, body = ErrorBody),
    )
)]
async fn get_spot(
    State(state): State<AppState>,
    id: Result<Path<Uuid>, PathRejection>,
) -> Result<Json<Spot>, AppError> {
    let Path(id) = id.map_err(|e| AppError::BadRequest(e.body_text()))?;
    repo::find_spot(&state.db, id)
        .await?
        .map(Json)
        .ok_or_else(|| AppError::NotFound(format!("spot {id} not found")))
}
