#![allow(clippy::unwrap_used, clippy::expect_used)]

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use plan_trip_server::http::router;
use plan_trip_server::store::Store;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn app() -> Router {
    router(Store::open(":memory:").await.unwrap())
}

async fn send(app: &Router, method: &str, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(body.map_or_else(Body::empty, |b| Body::from(b.to_string())))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, json)
}

/// Creates a 3-day trip from 2026-12-24 and returns its id.
async fn christmas_trip(app: &Router) -> u64 {
    let (status, trip) = send(
        app,
        "POST",
        "/trips",
        Some(json!({"title": "京都", "start_date": "2026-12-24", "days": 3})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    trip["id"].as_u64().unwrap()
}

fn temple(starts_at: &str, ends_at: &str) -> Value {
    json!({
        "starts_at": starts_at,
        "ends_at": ends_at,
        "kind": {"type": "activity"},
        "title": "清水寺",
        "place_id": 7,
    })
}

#[tokio::test]
async fn created_trip_and_item_show_up_on_get() {
    let app = app().await;
    let (status, trip) = send(
        &app,
        "POST",
        "/trips",
        Some(json!({"title": " 京都 ", "start_date": "2026-12-24", "days": 3})),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = trip["id"].as_u64().unwrap();
    assert_eq!(
        trip,
        json!({"id": id, "title": "京都", "start_date": "2026-12-24", "days": 3, "version": 0})
    );

    let (status, item) = send(
        &app,
        "POST",
        &format!("/trips/{id}/items"),
        Some(temple("2026-12-24T09:00:00", "2026-12-24T10:30:00")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let item_id = item["id"].as_u64().unwrap();
    let expected_item = json!({
        "id": item_id,
        "starts_at": "2026-12-24T09:00:00",
        "ends_at": "2026-12-24T10:30:00",
        "kind": {"type": "activity"},
        "title": "清水寺",
        "place_id": 7,
        "version": 0,
    });
    assert_eq!(item, expected_item);

    let (status, got) = send(&app, "GET", &format!("/trips/{id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        got,
        json!({
            "id": id, "title": "京都", "start_date": "2026-12-24", "days": 3, "version": 0,
            "items": [expected_item],
        })
    );
}

#[tokio::test]
async fn get_unknown_trip_is_not_found() {
    let app = app().await;
    christmas_trip(&app).await;
    for uri in ["/trips/999", "/trips/0", "/trips/-1"] {
        assert_eq!(
            send(&app, "GET", uri, None).await.0,
            StatusCode::NOT_FOUND,
            "{uri}"
        );
    }
}

#[tokio::test]
async fn items_are_ordered_by_start_then_id() {
    let app = app().await;
    let trip = christmas_trip(&app).await;
    let uri = format!("/trips/{trip}/items");
    let mut ids = Vec::new();
    for (start, end) in [
        ("2026-12-25T09:00:00", "2026-12-25T10:00:00"),
        ("2026-12-24T18:00:00", "2026-12-24T19:00:00"),
        ("2026-12-25T09:00:00", "2026-12-25T09:30:00"),
    ] {
        let (_, item) = send(&app, "POST", &uri, Some(temple(start, end))).await;
        ids.push(item["id"].as_u64().unwrap());
    }
    let (_, got) = send(&app, "GET", &format!("/trips/{trip}"), None).await;
    let order: Vec<u64> = got["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_u64().unwrap())
        .collect();
    assert_eq!(order, vec![ids[1], ids[0], ids[2]]);
}

#[tokio::test]
async fn every_kind_round_trips() {
    let app = app().await;
    let trip = christmas_trip(&app).await;
    let mut kinds = vec![
        json!({"type": "activity"}),
        json!({"type": "lodging"}),
        json!({"type": "note"}),
    ];
    for mode in ["walk", "train", "bus", "car", "flight", "ferry"] {
        kinds.push(json!({"type": "transport", "mode": mode}));
    }
    for kind in &kinds {
        let mut body = temple("2026-12-24T09:00:00", "2026-12-24T10:00:00");
        body["kind"] = kind.clone();
        let (status, item) = send(&app, "POST", &format!("/trips/{trip}/items"), Some(body)).await;
        assert_eq!(status, StatusCode::CREATED, "{kind}");
        assert_eq!(&item["kind"], kind);
    }
    let (_, got) = send(&app, "GET", &format!("/trips/{trip}"), None).await;
    let stored: Vec<Value> = got["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["kind"].clone())
        .collect();
    assert_eq!(stored, kinds);
}

#[tokio::test]
async fn place_id_is_optional() {
    let app = app().await;
    let trip = christmas_trip(&app).await;
    let mut body = temple("2026-12-24T09:00:00", "2026-12-24T10:00:00");
    body.as_object_mut().unwrap().remove("place_id");
    let (status, item) = send(&app, "POST", &format!("/trips/{trip}/items"), Some(body)).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(item["place_id"], Value::Null);
    let (_, got) = send(&app, "GET", &format!("/trips/{trip}"), None).await;
    assert_eq!(got["items"][0]["place_id"], Value::Null);
}

#[tokio::test]
async fn update_with_current_version_bumps_it() {
    let app = app().await;
    let trip = christmas_trip(&app).await;
    let (_, item) = send(
        &app,
        "POST",
        &format!("/trips/{trip}/items"),
        Some(temple("2026-12-24T09:00:00", "2026-12-24T10:00:00")),
    )
    .await;
    let item_uri = format!("/trips/{trip}/items/{}", item["id"]);
    let change = json!({
        "starts_at": "2026-12-25T13:00:00",
        "ends_at": "2026-12-25T14:00:00",
        "kind": {"type": "transport", "mode": "train"},
        "title": "嵐山へ",
        "place_id": null,
    });

    let mut body = change.clone();
    body["version"] = json!(0);
    let (status, updated) = send(&app, "PUT", &item_uri, Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    let mut expected = change.clone();
    expected["id"] = item["id"].clone();
    expected["version"] = json!(1);
    assert_eq!(updated, expected);

    let (_, got) = send(&app, "GET", &format!("/trips/{trip}"), None).await;
    assert_eq!(got["items"], json!([expected]));

    let mut body = change;
    body["version"] = json!(1);
    let (status, again) = send(&app, "PUT", &item_uri, Some(body)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again["version"], json!(2));
}

#[tokio::test]
async fn update_with_stale_version_conflicts_and_changes_nothing() {
    let app = app().await;
    let trip = christmas_trip(&app).await;
    let (_, item) = send(
        &app,
        "POST",
        &format!("/trips/{trip}/items"),
        Some(temple("2026-12-24T09:00:00", "2026-12-24T10:00:00")),
    )
    .await;
    let item_uri = format!("/trips/{trip}/items/{}", item["id"]);
    let mut first = temple("2026-12-24T11:00:00", "2026-12-24T12:00:00");
    first["version"] = json!(0);
    assert_eq!(
        send(&app, "PUT", &item_uri, Some(first)).await.0,
        StatusCode::OK
    );
    let (_, before) = send(&app, "GET", &format!("/trips/{trip}"), None).await;

    for stale in [json!(0), json!(5), json!(u64::MAX)] {
        let mut body = temple("2026-12-26T11:00:00", "2026-12-26T12:00:00");
        body["version"] = stale.clone();
        let (status, conflict) = send(&app, "PUT", &item_uri, Some(body)).await;
        assert_eq!(status, StatusCode::CONFLICT, "{stale}");
        assert_eq!(conflict, json!({"current_version": 1}));
    }
    let (_, after) = send(&app, "GET", &format!("/trips/{trip}"), None).await;
    assert_eq!(after, before);
}

#[tokio::test]
async fn item_of_another_trip_is_not_found() {
    let app = app().await;
    let trip_a = christmas_trip(&app).await;
    let trip_b = christmas_trip(&app).await;
    let (_, item) = send(
        &app,
        "POST",
        &format!("/trips/{trip_a}/items"),
        Some(temple("2026-12-24T09:00:00", "2026-12-24T10:00:00")),
    )
    .await;
    let mut body = temple("2026-12-24T11:00:00", "2026-12-24T12:00:00");
    body["version"] = json!(0);
    for uri in [
        format!("/trips/{trip_b}/items/{}", item["id"]),
        format!("/trips/999/items/{}", item["id"]),
        format!("/trips/{trip_a}/items/999"),
        format!("/trips/{trip_a}/items/0"),
    ] {
        let (status, _) = send(&app, "PUT", &uri, Some(body.clone())).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
    }
    let (status, _) = send(
        &app,
        "POST",
        "/trips/999/items",
        Some(temple("2026-12-24T09:00:00", "2026-12-24T10:00:00")),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_, a) = send(&app, "GET", &format!("/trips/{trip_a}"), None).await;
    assert_eq!(a["items"][0]["starts_at"], "2026-12-24T09:00:00");
    let (_, b) = send(&app, "GET", &format!("/trips/{trip_b}"), None).await;
    assert_eq!(b["items"], json!([]));
}

#[tokio::test]
async fn invalid_trips_are_rejected_with_a_code() {
    let app = app().await;
    let cases = [
        (
            json!({"title": "  ", "start_date": "2026-12-24", "days": 3}),
            "empty_title",
        ),
        (
            json!({"title": "京都", "start_date": "2026-12-24", "days": 0}),
            "invalid_length",
        ),
        (
            json!({"title": "京都", "start_date": "2026-12-24", "days": 61}),
            "invalid_length",
        ),
        (
            json!({"title": "京都", "start_date": "2026-12-24", "days": 70_000}),
            "invalid_length",
        ),
        (
            json!({"title": "京都", "start_date": "2026-12-24", "days": -1}),
            "invalid_length",
        ),
        (
            json!({"title": "京都", "start_date": "24/12/2026", "days": 3}),
            "invalid_date",
        ),
        (
            json!({"title": "京都", "start_date": "9999-12-31", "days": 1}),
            "date_out_of_range",
        ),
        (
            json!({"title": "京都", "start_date": "2026-12-24"}),
            "invalid_body",
        ),
    ];
    for (body, code) in cases {
        let (status, error) = send(&app, "POST", "/trips", Some(body.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
        assert_eq!(error, json!({"error": code}), "{body}");
    }
}

#[tokio::test]
async fn invalid_items_are_rejected_with_a_code() {
    let app = app().await;
    let trip = christmas_trip(&app).await;
    let uri = format!("/trips/{trip}/items");
    let (_, item) = send(
        &app,
        "POST",
        &uri,
        Some(temple("2026-12-24T09:00:00", "2026-12-24T10:00:00")),
    )
    .await;
    let item_uri = format!("{uri}/{}", item["id"]);
    let mut blank = temple("2026-12-24T09:00:00", "2026-12-24T10:00:00");
    blank["title"] = json!(" ");
    let mut zero_place = temple("2026-12-24T09:00:00", "2026-12-24T10:00:00");
    zero_place["place_id"] = json!(0);
    let mut unknown_kind = temple("2026-12-24T09:00:00", "2026-12-24T10:00:00");
    unknown_kind["kind"] = json!({"type": "flight"});
    let cases = [
        (
            temple("2026-12-23T22:00:00", "2026-12-24T01:00:00"),
            "slot_out_of_trip",
        ),
        (
            temple("2026-12-26T22:00:00", "2026-12-27T00:00:01"),
            "slot_out_of_trip",
        ),
        (
            temple("2026-12-24T10:00:00", "2026-12-24T10:00:00"),
            "empty_slot",
        ),
        (
            temple("2026-12-24T10:00:00", "2026-12-24T09:00:00"),
            "empty_slot",
        ),
        (
            temple("明日の朝", "2026-12-24T10:00:00"),
            "invalid_datetime",
        ),
        (
            temple("2026-12-24T09:00:00", "2026-12-24T10:00:00Z"),
            "invalid_datetime",
        ),
        (blank, "empty_title"),
        (zero_place, "invalid_place_id"),
        (unknown_kind, "invalid_body"),
    ];
    for (body, code) in cases {
        let (status, error) = send(&app, "POST", &uri, Some(body.clone())).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "POST {body}");
        assert_eq!(error, json!({"error": code}), "POST {body}");

        let mut update = body.clone();
        update["version"] = json!(0);
        let (status, error) = send(&app, "PUT", &item_uri, Some(update)).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "PUT {body}");
        assert_eq!(error, json!({"error": code}), "PUT {body}");
    }
    let (_, got) = send(&app, "GET", &format!("/trips/{trip}"), None).await;
    assert_eq!(got["items"].as_array().map(Vec::len), Some(1));
    assert_eq!(got["items"][0]["version"], 0);
}

#[tokio::test]
async fn item_may_end_at_the_midnight_that_ends_the_trip() {
    let app = app().await;
    let trip = christmas_trip(&app).await;
    let (status, item) = send(
        &app,
        "POST",
        &format!("/trips/{trip}/items"),
        Some(temple("2026-12-24T00:00:00", "2026-12-27T00:00:00")),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(item["ends_at"], "2026-12-27T00:00:00");
}

#[tokio::test]
async fn openapi_lists_every_path() {
    let app = app().await;
    let (status, doc) = send(&app, "GET", "/openapi.json", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(doc["openapi"], "3.1.0");
    let mut paths: Vec<&String> = doc["paths"].as_object().unwrap().keys().collect();
    paths.sort();
    assert_eq!(
        paths,
        vec![
            "/trips",
            "/trips/{trip_id}",
            "/trips/{trip_id}/items",
            "/trips/{trip_id}/items/{item_id}",
        ]
    );
}
