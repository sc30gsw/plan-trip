use axum::{
    Json, Router,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    routing::{get, post},
};
use std::collections::HashMap;

use serde::Deserialize;
use utoipa::{IntoParams, OpenApi};
use uuid::Uuid;

use crate::{
    AppState,
    domain::{
        AreaSummary, ErrorBody, MAX_IDS, Preferences, Recommendation, RecommendationsResponse,
        Spot, SpotsResponse, TagSummary,
    },
    error::AppError,
    ranking::rank,
    repo,
};

#[derive(OpenApi)]
#[openapi(
    info(title = "plan-trip recommend API", version = "0.1.0"),
    paths(recommend, list_areas, list_tags, get_spot, get_spots),
    components(schemas(
        Preferences,
        Recommendation,
        RecommendationsResponse,
        Spot,
        SpotsResponse,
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
        .route("/api/spots", get(get_spots))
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

    let candidates = repo::find_candidates(
        &state.db,
        prefs.area.trim(),
        prefs.budget,
        &prefs.exclude_spot_ids,
        &prefs.interests,
        prefs.limit(),
    )
    .await?;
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

#[derive(Debug, Deserialize, IntoParams)]
struct SpotsQuery {
    /// カンマ区切りのスポット ID（最大 100 件）
    ids: String,
}

/// 複数スポットをまとめて取得する（計画側が旅程のスポットを表示する用）。
#[utoipa::path(
    get,
    path = "/api/spots",
    params(SpotsQuery),
    responses(
        (status = 200, body = SpotsResponse),
        (status = 400, body = ErrorBody),
    )
)]
async fn get_spots(
    State(state): State<AppState>,
    q: Result<Query<SpotsQuery>, QueryRejection>,
) -> Result<Json<SpotsResponse>, AppError> {
    let Query(q) = q.map_err(|e| AppError::BadRequest(e.body_text()))?;
    let ids = parse_ids(&q.ids).map_err(AppError::BadRequest)?;

    let mut found: HashMap<Uuid, Spot> = repo::find_spots(&state.db, &ids)
        .await?
        .into_iter()
        .map(|s| (s.id, s))
        .collect();
    let (mut spots, mut missing_ids) = (Vec::new(), Vec::new());
    for id in ids {
        match found.remove(&id) {
            Some(spot) => spots.push(spot),
            None => missing_ids.push(id),
        }
    }
    Ok(Json(SpotsResponse { spots, missing_ids }))
}

/// "a,b,c" を重複なし・出現順の UUID 列にする。
fn parse_ids(raw: &str) -> Result<Vec<Uuid>, String> {
    let mut ids: Vec<Uuid> = Vec::new();
    for part in raw.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let id = Uuid::parse_str(part).map_err(|_| format!("invalid spot id: {part}"))?;
        if ids.contains(&id) {
            continue;
        }
        if ids.len() == MAX_IDS {
            return Err(format!("ids must have at most {MAX_IDS} ids"));
        }
        ids.push(id);
    }
    if ids.is_empty() {
        return Err("ids must not be empty".into());
    }
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_ids_dedupes_keeps_order_and_trims() {
        let a = "00000000-0000-0000-0000-000000000002";
        let b = "00000000-0000-0000-0000-000000000001";
        let ids = parse_ids(&format!(" {a}, {b},{a},")).unwrap();
        assert_eq!(
            ids,
            [Uuid::parse_str(a).unwrap(), Uuid::parse_str(b).unwrap()]
        );
    }

    #[test]
    fn parse_ids_rejects_empty_invalid_and_too_many() {
        assert!(parse_ids("").is_err());
        assert!(parse_ids(" , ").is_err());
        assert!(parse_ids("nope").is_err());
        let many: Vec<_> = (0..=MAX_IDS as u128)
            .map(|n| Uuid::from_u128(n).to_string())
            .collect();
        assert!(parse_ids(&many.join(",")).is_err());
        assert!(parse_ids(&many[..MAX_IDS].join(",")).is_ok());
    }
}
