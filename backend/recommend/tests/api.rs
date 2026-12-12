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

async fn send(db: PgPool, req: Request<Body>) -> (StatusCode, Value) {
    let res = recommend::app(AppState { db }).oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn post(db: PgPool, body: Value) -> (StatusCode, Value) {
    let req = Request::post("/api/recommendations")
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    send(db, req).await
}

async fn get(db: PgPool, uri: &str) -> (StatusCode, Value) {
    send(db, Request::get(uri).body(Body::empty()).unwrap()).await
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

#[sqlx::test]
async fn spreads_categories_when_no_interests(db: PgPool) {
    let (_, body) = post(db, json!({ "area": "京都", "limit": 3 })).await;
    let categories: Vec<_> = body["recommendations"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["spot"]["category"].as_str().unwrap().to_string())
        .collect();
    // 京都は temple 2 / food 2 / nature 1。上位 3 件は全部違うカテゴリになる
    let mut unique = categories.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 3, "{categories:?}");
}

#[sqlx::test]
async fn lists_areas_by_spot_count(db: PgPool) {
    let (status, body) = get(db, "/api/areas").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!([
            { "name": "京都", "spot_count": 5 },
            { "name": "東京", "spot_count": 4 },
            { "name": "沖縄", "spot_count": 3 },
        ])
    );
}

#[sqlx::test]
async fn lists_tags_for_area_counting_each_spot_once(db: PgPool) {
    let (status, body) = get(db, "/api/tags?area=%E4%BA%AC%E9%83%BD").await; // 京都
    assert_eq!(status, StatusCode::OK);
    let top: Vec<_> = body.as_array().unwrap()[..4].to_vec();
    // temple は category と tags の両方に入っているが、スポット数 (2) で数える
    assert_eq!(
        top,
        [
            json!({ "tag": "photo", "spot_count": 3 }),
            json!({ "tag": "food", "spot_count": 2 }),
            json!({ "tag": "history", "spot_count": 2 }),
            json!({ "tag": "temple", "spot_count": 2 }),
        ]
    );
}

#[sqlx::test]
async fn lists_tags_across_all_areas_without_filter(db: PgPool) {
    let (status, body) = get(db, "/api/tags").await;
    assert_eq!(status, StatusCode::OK);
    let tags: Vec<_> = body
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["tag"].as_str().unwrap())
        .collect();
    assert!(tags.contains(&"beach"), "沖縄のタグも含む: {tags:?}");
}

#[sqlx::test]
async fn gets_spot_by_id(db: PgPool) {
    let (status, body) = get(
        db.clone(),
        "/api/spots/00000000-0000-0000-0000-000000000001",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["name"], "伏見稲荷大社");

    let (status, body) = get(
        db.clone(),
        "/api/spots/00000000-0000-0000-0000-0000000000ff",
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body["error"].is_string());

    let (status, body) = get(db, "/api/spots/not-a-uuid").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].is_string());
}

#[sqlx::test]
async fn serves_openapi_with_all_endpoints(db: PgPool) {
    let (status, body) = get(db, "/api/openapi.json").await;
    assert_eq!(status, StatusCode::OK);
    let paths = body["paths"].as_object().unwrap();
    for p in [
        "/api/recommendations",
        "/api/areas",
        "/api/tags",
        "/api/spots",
        "/api/spots/{id}",
    ] {
        assert!(paths.contains_key(p), "missing {p}");
    }
}

#[sqlx::test]
async fn excludes_spots_already_in_plan(db: PgPool) {
    // 伏見稲荷大社と清水寺は旅程に入っている前提
    let (status, body) = post(
        db,
        json!({
            "area": "京都",
            "interests": ["temple", "photo"],
            "exclude_spot_ids": [
                "00000000-0000-0000-0000-000000000001",
                "00000000-0000-0000-0000-000000000005"
            ]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let n = names(&body);
    assert_eq!(n.len(), 3, "京都 5 件から 2 件除外: {n:?}");
    assert!(!n.contains(&"伏見稲荷大社".to_string()));
    assert!(!n.contains(&"清水寺".to_string()));
    assert_eq!(n[0], "嵐山竹林の小径");
}

#[sqlx::test]
async fn ignores_unknown_exclude_ids(db: PgPool) {
    // 存在しない ID と、別エリア（東京の浅草寺）の ID
    let (status, body) = post(
        db,
        json!({
            "area": "京都",
            "exclude_spot_ids": [
                "00000000-0000-0000-0000-0000000000ff",
                "00000000-0000-0000-0000-000000000006"
            ]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&body).len(), 5);
}

#[sqlx::test]
async fn rejects_unknown_fields(db: PgPool) {
    // exclude_spot_ids の綴り間違い。黙って無視すると除外が効かない
    let (status, body) = post(
        db,
        json!({
            "area": "京都",
            "exclude_spot_id": ["00000000-0000-0000-0000-000000000001"]
        }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].is_string(), "{body}");
}

#[sqlx::test]
async fn finds_best_match_in_large_area(db: PgPool) {
    // 一致しないスポット 60 件（名前は "A…" で先に並ぶ）と、一致するスポット 1 件（"Z…"）
    for n in 0..60 {
        sqlx::query(
            "INSERT INTO spots (id, name, area, category, tags, price_level) \
             VALUES ($1, $2, '大阪', 'food', '{food}', 1)",
        )
        .bind(uuid::Uuid::new_v4())
        .bind(format!("A{n:02}"))
        .execute(&db)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO spots (id, name, area, category, tags, price_level) \
         VALUES ($1, 'Z城', '大阪', 'castle', '{castle,history}', 1)",
    )
    .bind(uuid::Uuid::new_v4())
    .execute(&db)
    .await
    .unwrap();

    let (status, body) = post(
        db.clone(),
        json!({ "area": "大阪", "interests": ["castle"] }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(names(&body)[0], "Z城");

    // 1 カテゴリから limit 件まで選べる（候補をカテゴリごとに limit 件残している）
    let (status, body) = post(
        db,
        json!({ "area": "大阪", "interests": ["food"], "limit": 20 }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let expected: Vec<_> = (0..20).map(|n| format!("A{n:02}")).collect();
    assert_eq!(names(&body), expected);
}

#[sqlx::test]
async fn rejects_invalid_exclude_ids(db: PgPool) {
    let (status, _) = post(
        db.clone(),
        json!({ "area": "京都", "exclude_spot_ids": ["nope"] }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let many: Vec<_> = (0..101u128)
        .map(|n| uuid::Uuid::from_u128(n).to_string())
        .collect();
    let (status, _) = post(db, json!({ "area": "京都", "exclude_spot_ids": many })).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[sqlx::test]
async fn gets_spots_in_requested_order_with_missing_ids(db: PgPool) {
    let (status, body) = get(
        db,
        "/api/spots?ids=00000000-0000-0000-0000-000000000005,\
         00000000-0000-0000-0000-0000000000ff,\
         00000000-0000-0000-0000-000000000001",
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let spot_names: Vec<_> = body["spots"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["name"].as_str().unwrap())
        .collect();
    assert_eq!(spot_names, ["清水寺", "伏見稲荷大社"]);
    assert_eq!(
        body["missing_ids"],
        json!(["00000000-0000-0000-0000-0000000000ff"])
    );
}

#[sqlx::test]
async fn get_spots_requires_valid_ids(db: PgPool) {
    for uri in ["/api/spots", "/api/spots?ids=", "/api/spots?ids=nope"] {
        let (status, body) = get(db.clone(), uri).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{uri}");
        assert!(body["error"].is_string());
    }
}
