//! Executable specification of the HTTP API. Each test carries one behavior ID.
//! `scripts/gen-spec.sh` adds the `/// B-` lines below to docs/spec.md.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;
use axum::body::Body;
use axum::http::Request;
use http_body_util::BodyExt;
use serde_json::{Value, json};
use tower::ServiceExt;

/// Server clock fixed at 2026-12-25T09:15:00+09:00.
fn server() -> Router {
    app(AppState::new(Arc::new(|| {
        "2026-12-25T00:15:00Z".parse().unwrap()
    })))
}

async fn call(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let req = Request::builder().method(method).uri(uri);
    let req = match body {
        Some(b) => req
            .header("content-type", "application/json")
            .body(Body::from(b.to_string())),
        None => req.body(Body::empty()),
    }
    .unwrap();
    let res = app.clone().oneshot(req).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// A 3-day trip from 2026-12-24 with 清水寺 (day 0, 10:00-11:30) and 旅館 (day 0, 15:00 to 10:00 next day).
async fn kyoto(app: &Router) {
    let (s, _) = call(
        app,
        "POST",
        "/trips",
        Some(json!({"title": "京都", "start_date": "2026-12-24", "days": 3})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    for (title, kind, start, minutes) in [
        ("清水寺", json!({"type": "activity"}), "10:00", 90),
        ("旅館", json!({"type": "lodging"}), "15:00", 19 * 60),
    ] {
        let body = json!({"day": 0, "kind": kind, "title": title, "slot": {"start": start, "minutes": minutes}});
        let (s, _) = call(app, "POST", "/trips/1/items", Some(body)).await;
        assert_eq!(s, StatusCode::CREATED);
    }
}

fn titles(v: &Value) -> Vec<&str> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|i| i["title"].as_str().unwrap())
        .collect()
}

/// B-029: 旅行を作ると 201 で返り、id と、初日から日数分を数えた最終日を持つ。
#[tokio::test]
async fn b029_create_trip() {
    let app = server();
    let (s, v) = call(
        &app,
        "POST",
        "/trips",
        Some(json!({"title": " 京都 ", "start_date": "2026-12-30", "days": 3})),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(
        v,
        json!({"id": 1, "title": "京都", "start_date": "2026-12-30", "end_date": "2027-01-01", "days": 3, "items": []})
    );
    let (_, v) = call(
        &app,
        "POST",
        "/trips",
        Some(json!({"title": "沖縄", "start_date": "2027-03-01", "days": 1})),
    )
    .await;
    assert_eq!(
        (v["id"].clone(), v["end_date"].clone()),
        (json!(2), json!("2027-03-01"))
    );
    assert_eq!(call(&app, "GET", "/trips/2", None).await.1["title"], "沖縄");
}

/// B-030: 指定した日時にしている予定と次の予定を返す。日時は時差付きで受け、日本時間に直して答える。
#[tokio::test]
async fn b030_now_at_instant_in_jst() {
    let app = server();
    kyoto(&app).await;
    let (s, v) = call(&app, "GET", "/trips/1/now?at=2026-12-24T01:30:59Z", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["status"], "during_trip");
    assert_eq!(v["at"], "2026-12-24T10:30:00+09:00");
    assert_eq!(v["day"], 0);
    assert_eq!(titles(&v["current"]), vec!["清水寺"]);
    assert_eq!(v["current"][0]["starts_at"], "2026-12-24T10:00:00+09:00");
    assert_eq!(v["current"][0]["ends_at"], "2026-12-24T11:30:00+09:00");
    assert_eq!(titles(&v["next"]), vec!["旅館"]);
    let (_, v) = call(
        &app,
        "GET",
        "/trips/1/now?at=2026-12-25T07:00:00%2B09:00",
        None,
    )
    .await;
    assert_eq!(
        (v["day"].clone(), titles(&v["current"])),
        (json!(1), vec!["旅館"])
    );
    assert_eq!(v["current"][0]["ends_at"], "2026-12-25T10:00:00+09:00");
    assert_eq!(titles(&v["next"]), Vec::<&str>::new());
}

/// B-031: at を省くと、サーバーの現在時刻で答える。
#[tokio::test]
async fn b031_now_defaults_to_clock() {
    let app = server();
    kyoto(&app).await;
    let (s, v) = call(&app, "GET", "/trips/1/now", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["at"], "2026-12-25T09:15:00+09:00");
    assert_eq!(titles(&v["current"]), vec!["旅館"]);
}

/// B-032: 時差のない日時や日時として読めない at は 400 invalid_at になる。
#[tokio::test]
async fn b032_invalid_at() {
    let app = server();
    kyoto(&app).await;
    for at in ["2026-12-24T10:30:00", "tomorrow", "-0001-01-01T00:00:00Z"] {
        let (s, v) = call(&app, "GET", &format!("/trips/1/now?at={at}"), None).await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::BAD_REQUEST, json!("invalid_at")),
            "{at}"
        );
    }
}

/// B-033: 存在しない旅行は 404 trip_not_found になる。
#[tokio::test]
async fn b033_unknown_trip() {
    let app = server();
    let item = json!({"day": 0, "kind": {"type": "note"}, "title": "x"});
    for (method, uri, body) in [
        ("GET", "/trips/1", None),
        ("GET", "/trips/1/now", None),
        ("POST", "/trips/1/items", Some(item)),
    ] {
        let (s, v) = call(&app, method, uri, body).await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::NOT_FOUND, json!("trip_not_found")),
            "{uri}"
        );
    }
}

/// B-034: 旅行と予定の入力の誤りは 422 とエラーコードで返し、何も保存しない。
#[tokio::test]
async fn b034_validation_errors() {
    let app = server();
    for (body, code) in [
        (
            json!({"title": "x", "start_date": "2026-02-30", "days": 1}),
            "invalid_date",
        ),
        (
            json!({"title": "x", "start_date": "2026-2-03", "days": 1}),
            "invalid_date",
        ),
        (
            json!({"title": "x", "start_date": "2026-12-245", "days": 1}),
            "invalid_date",
        ),
        (
            json!({"title": "x", "start_date": "2026/12/24", "days": 1}),
            "invalid_date",
        ),
        (
            json!({"title": "x", "start_date": "2026-12-2x", "days": 1}),
            "invalid_date",
        ),
        (
            json!({"title": "x", "start_date": "0000-12-24", "days": 1}),
            "invalid_date",
        ),
        (
            json!({"title": "x", "start_date": "9999-12-31", "days": 1}),
            "invalid_date",
        ),
        (
            json!({"title": "x", "start_date": "2026-12-24", "days": 61}),
            "invalid_length",
        ),
        (
            json!({"title": " ", "start_date": "2026-12-24", "days": 1}),
            "empty_title",
        ),
    ] {
        let (s, v) = call(&app, "POST", "/trips", Some(body)).await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::UNPROCESSABLE_ENTITY, json!(code))
        );
    }
    kyoto(&app).await;
    let item = |day: u16, title: &str, start: &str, minutes: u16| json!({"day": day, "kind": {"type": "activity"}, "title": title, "slot": {"start": start, "minutes": minutes}});
    for (body, code) in [
        (item(3, "x", "10:00", 1), "day_out_of_range"),
        (item(0, " ", "10:00", 1), "empty_title"),
        (item(0, "x", "24:00", 1), "invalid_time"),
        (item(0, "x", "9:00", 1), "invalid_time"),
        (item(0, "x", "09-00", 1), "invalid_time"),
        (item(0, "x", "0a:00", 1), "invalid_time"),
        (item(0, "x", "10:00", 0), "empty_slot"),
        (item(2, "x", "23:00", 61), "slot_past_trip_end"),
    ] {
        let (s, v) = call(&app, "POST", "/trips/1/items", Some(body)).await;
        assert_eq!(
            (s, v["code"].clone()),
            (StatusCode::UNPROCESSABLE_ENTITY, json!(code))
        );
        assert!(!v["message"].as_str().unwrap().is_empty());
    }
    assert_eq!(
        call(&app, "GET", "/trips/2", None).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&app, "GET", "/trips/1", None).await.1["items"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
}

/// B-035: 旅行の初日より前は before_trip、最終日の24:00以降は after_trip を返す。
#[tokio::test]
async fn b035_outside_trip() {
    let app = server();
    kyoto(&app).await;
    let (_, v) = call(&app, "GET", "/trips/1/now?at=2026-12-23T14:59:00Z", None).await;
    assert_eq!(
        v,
        json!({"status": "before_trip", "at": "2026-12-23T23:59:00+09:00"})
    );
    let (_, v) = call(&app, "GET", "/trips/1/now?at=2026-12-26T15:00:00Z", None).await;
    assert_eq!(
        v,
        json!({"status": "after_trip", "at": "2026-12-27T00:00:00+09:00"})
    );
}

/// B-036: 予定の種類（交通手段を含む）、タイトル、場所、時間は登録した通りに返す。時間のない予定は時刻を持たない。
#[tokio::test]
async fn b036_items_round_trip() {
    let app = server();
    kyoto(&app).await;
    let modes = ["walk", "train", "bus", "car", "flight", "ferry"];
    for (i, mode) in modes.iter().enumerate() {
        let body = json!({"day": 1, "kind": {"type": "transport", "mode": mode}, "title": mode, "place_id": 7, "slot": {"start": format!("0{i}:05"), "minutes": 5}});
        let (s, v) = call(&app, "POST", "/trips/1/items", Some(body)).await;
        assert_eq!(s, StatusCode::CREATED);
        assert_eq!(v["kind"], json!({"type": "transport", "mode": mode}));
        assert_eq!(
            (v["place_id"].clone(), v["day"].clone()),
            (json!(7), json!(1))
        );
        assert_eq!(
            v["slot"],
            json!({"start": format!("0{i}:05"), "minutes": 5})
        );
        assert_eq!(v["id"], json!(i + 3));
    }
    let note = json!({"day": 2, "kind": {"type": "note"}, "title": "お土産", "place_id": 0});
    let (_, v) = call(&app, "POST", "/trips/1/items", Some(note)).await;
    assert_eq!(
        v,
        json!({"id": 9, "day": 2, "kind": {"type": "note"}, "title": "お土産", "place_id": null, "slot": null, "starts_at": null, "ends_at": null})
    );
    let (_, v) = call(&app, "GET", "/trips/1", None).await;
    let kinds: Vec<&str> = v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["kind"]["type"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        [
            "activity",
            "lodging",
            "transport",
            "transport",
            "transport",
            "transport",
            "transport",
            "transport",
            "note"
        ]
    );
}

/// B-037: OpenAPI 文書は /openapi.json で返し、コミット済みの api/openapi.json と一致する。UPDATE_OPENAPI=1 で書き直す。
#[tokio::test]
async fn b037_openapi_is_committed() {
    let generated = openapi().to_pretty_json().unwrap() + "\n";
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../openapi.json");
    if std::env::var_os("UPDATE_OPENAPI").is_some() {
        std::fs::write(path, &generated).unwrap();
    }
    let committed = std::fs::read_to_string(path).unwrap_or_default();
    assert!(
        committed == generated,
        "api/openapi.json is stale. Run UPDATE_OPENAPI=1 cargo test b037"
    );
    let (s, served) = call(&server(), "GET", "/openapi.json", None).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(served, serde_json::from_str::<Value>(&generated).unwrap());
    assert!(served["paths"]["/trips/{trip_id}/now"]["get"].is_object());
}
