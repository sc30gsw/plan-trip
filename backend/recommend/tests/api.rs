//! 実際の PostgreSQL（マイグレーション＋シード済み）に対して HTTP API を叩く統合テスト。
//! `DATABASE_URL` が必要。`#[sqlx::test]` がテストごとに使い捨ての DB を作る。

use std::sync::Arc;

use async_trait::async_trait;
use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use recommend::{
    AppState, FallbackJudge,
    domain::{Judgment, Preferences, RecommendationsResponse, Spot},
    judge::{Judge, JudgeError, RuleJudge},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

/// 常に失敗する判定器（Jev 障害の代わり）。
struct DownJudge;

#[async_trait]
impl Judge for DownJudge {
    fn name(&self) -> &'static str {
        "jev"
    }
    async fn judge(&self, _: &Preferences, _: &[Spot]) -> Result<Vec<Judgment>, JudgeError> {
        Err(JudgeError::InvalidResponse("down".into()))
    }
}

/// 名前の長さだけで決める判定器（ルールと違う順位になることを確かめる用）。
struct NameLengthJudge;

#[async_trait]
impl Judge for NameLengthJudge {
    fn name(&self) -> &'static str {
        "jev"
    }
    async fn judge(&self, _: &Preferences, c: &[Spot]) -> Result<Vec<Judgment>, JudgeError> {
        Ok(c.iter()
            .map(|s| Judgment {
                spot_id: s.id,
                score: (s.name.chars().count() as f32 / 10.0).min(1.0),
                confidence: 0.6,
            })
            .collect())
    }
}

async fn post(db: PgPool, primary: Option<Arc<dyn Judge>>, body: Value) -> (StatusCode, Value) {
    let judge = FallbackJudge::new(primary, Arc::new(RuleJudge));
    let app = recommend::app(AppState { db, judge });
    let res = app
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
async fn rule_judge_ranks_by_interest_within_area_and_budget(db: PgPool) {
    let (status, body) = post(
        db,
        None,
        json!({ "area": "京都", "interests": ["temple", "photo"], "budget": 2, "limit": 3 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    // 京都・price<=2 のうち temple+photo 両方に当たる2件が先頭（同点は名前順）
    assert_eq!(names(&body), ["伏見稲荷大社", "清水寺", "嵐山竹林の小径"]);
    assert_eq!(body["recommendations"][0]["judged_by"], "rule");
    // 予算 4 の懐石は除外されている
    assert!(!names(&body).iter().any(|n| n.contains("懐石")));
}

#[sqlx::test]
async fn uses_primary_judge_when_it_succeeds(db: PgPool) {
    let (status, body) = post(
        db,
        Some(Arc::new(NameLengthJudge)),
        json!({ "area": "沖縄", "limit": 1 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&body), ["美ら海水族館"]);
    assert_eq!(body["recommendations"][0]["judged_by"], "jev");
}

#[sqlx::test]
async fn falls_back_to_rule_when_primary_fails(db: PgPool) {
    let (status, body) = post(
        db,
        Some(Arc::new(DownJudge)),
        json!({ "area": "東京", "interests": ["food"] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&body)[0], "築地場外市場");
    assert_eq!(body["recommendations"][0]["judged_by"], "rule");
}

#[sqlx::test]
async fn unknown_area_returns_empty_list(db: PgPool) {
    let (status, body) = post(db, None, json!({ "area": "北海道" })).await;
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
        let (status, body) = post(db.clone(), None, bad.clone()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{bad}");
        assert!(body["error"].is_string());
    }
}
