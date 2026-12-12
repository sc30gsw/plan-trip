//! 実際の PostgreSQL（マイグレーション＋シード済み）に対して HTTP API を叩く統合テスト。
//! `DATABASE_URL` が必要。`#[sqlx::test]` がテストごとに使い捨ての DB を作る。

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use recommend::{AppState, domain::RecommendationsResponse};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

async fn post(db: PgPool, body: Value) -> (StatusCode, Value) {
    let res = recommend::app(AppState { db })
        .oneshot(
            Request::post("/api/recommendations")
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

fn names(v: &Value) -> Vec<String> {
    let r: RecommendationsResponse = serde_json::from_value(v.clone()).unwrap();
    r.recommendations.into_iter().map(|r| r.spot.name).collect()
}

#[sqlx::test]
async fn ranks_by_interest_within_area_and_budget(db: PgPool) {
    let (status, body) = post(
        db,
        json!({ "area": "京都", "interests": ["temple", "photo"], "budget": 2, "limit": 3 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // 京都・price<=2 のうち temple+photo 両方に当たる2件が先頭（同点は名前順）
    assert_eq!(names(&body), ["伏見稲荷大社", "清水寺", "嵐山竹林の小径"]);
    assert_eq!(body["recommendations"][0]["score"], 1.0);
    // 予算 4 の懐石は除外されている
    assert!(!names(&body).iter().any(|n| n.contains("懐石")));
}

#[sqlx::test]
async fn defaults_to_five_results(db: PgPool) {
    let (status, body) = post(db, json!({ "area": "京都" })).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&body).len(), 5);
}

#[sqlx::test]
async fn unknown_area_returns_empty_list(db: PgPool) {
    let (status, body) = post(db, json!({ "area": "北海道" })).await;
    assert_eq!(status, StatusCode::OK);
    assert!(names(&body).is_empty());
}

#[sqlx::test]
async fn invalid_input_is_400(db: PgPool) {
    for bad in [
        json!({ "area": "" }),
        json!({ "area": "京都", "budget": 5 }),
        json!({ "area": "京都", "limit": 0 }),
        json!({ "interests": ["food"] }),
    ] {
        let (status, body) = post(db.clone(), bad.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
        assert!(body["error"].is_string());
    }
}
