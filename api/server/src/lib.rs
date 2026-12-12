//! HTTP API for plan-trip. Handlers parse JSON, call the domain, and keep trips in memory.
//!
//! Authentication, roles and the Turso store are not wired yet; every caller may read and write every trip.

pub mod wire;

use std::collections::BTreeMap;
use std::num::NonZeroU64;
use std::sync::{Arc, Mutex, PoisonError};

use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::{Json, Router};
use jiff::Timestamp;
use jiff::tz::Offset;
use plan_trip_domain::{Item, Moment, PlaceId, Plan, PlanError, Title, TripLength};
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use wire::{
    ApiError, ItemView, NewItem, NewTrip, NowQuery, NowView, TripView, format_date, format_instant,
    item_view, parse_date, plan_error,
};

/// Japan Standard Time. Japan has no daylight saving time.
const JST: Offset = Offset::constant(9);

pub type Clock = Arc<dyn Fn() -> Timestamp + Send + Sync>;

struct Trip {
    title: Title,
    plan: Plan,
}

pub struct AppState {
    trips: Mutex<BTreeMap<u64, Trip>>,
    clock: Clock,
}

impl AppState {
    pub fn new(clock: Clock) -> Arc<Self> {
        Arc::new(Self {
            trips: Mutex::new(BTreeMap::new()),
            clock,
        })
    }
}

type Shared = State<Arc<AppState>>;

pub struct Failure(StatusCode, ApiError);

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        (self.0, Json(self.1)).into_response()
    }
}

impl From<PlanError> for Failure {
    fn from(e: PlanError) -> Self {
        Self(StatusCode::UNPROCESSABLE_ENTITY, plan_error(e))
    }
}

const NOT_FOUND: Failure = Failure(
    StatusCode::NOT_FOUND,
    ApiError {
        code: "trip_not_found",
        message: "no trip has this id",
    },
);

const INVALID_AT: Failure = Failure(
    StatusCode::BAD_REQUEST,
    ApiError {
        code: "invalid_at",
        message: "at must be RFC 3339 with an offset, in years 1 to 9999",
    },
);

fn view(id: u64, trip: &Trip) -> TripView {
    let plan = &trip.plan;
    let last = plan.length().days() - 1;
    TripView {
        id,
        title: trip.title.as_str().to_owned(),
        start_date: format_date(plan.start()),
        end_date: plan
            .start()
            .add_days(last)
            .map(format_date)
            .unwrap_or_default(),
        days: plan.length().days(),
        items: plan.entries().iter().map(|e| entry(plan, e)).collect(),
    }
}

fn entry(plan: &Plan, e: &plan_trip_domain::Entry) -> ItemView {
    item_view(e, |t| plan.civil(t))
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "plan-trip API",
        description = "Plan a trip in Japan and ask what is scheduled at a given date and time. Times are Japan Standard Time (+09:00)."
    ),
    tags((name = "trips"))
)]
struct ApiDoc;

/// Create a trip.
#[utoipa::path(post, path = "/trips", tag = "trips", request_body = NewTrip,
    responses(
        (status = CREATED, body = TripView),
        (status = UNPROCESSABLE_ENTITY, body = ApiError, description = "invalid_length, invalid_date or empty_title"),
    ))]
async fn create_trip(
    State(s): Shared,
    Json(body): Json<NewTrip>,
) -> Result<(StatusCode, Json<TripView>), Failure> {
    let title = Title::new(&body.title)?;
    let plan = Plan::new(parse_date(&body.start_date)?, TripLength::new(body.days)?)?;
    let mut trips = s.trips.lock().unwrap_or_else(PoisonError::into_inner);
    let id = trips.len() as u64 + 1;
    let trip = Trip { title, plan };
    let out = view(id, &trip);
    trips.insert(id, trip);
    Ok((StatusCode::CREATED, Json(out)))
}

/// Get a trip and all its items.
#[utoipa::path(get, path = "/trips/{trip_id}", tag = "trips",
    params(("trip_id" = u64, Path)),
    responses(
        (status = OK, body = TripView),
        (status = NOT_FOUND, body = ApiError),
    ))]
async fn get_trip(State(s): Shared, Path(trip_id): Path<u64>) -> Result<Json<TripView>, Failure> {
    let trips = s.trips.lock().unwrap_or_else(PoisonError::into_inner);
    let trip = trips.get(&trip_id).ok_or(NOT_FOUND)?;
    Ok(Json(view(trip_id, trip)))
}

/// Add an item to a trip.
#[utoipa::path(post, path = "/trips/{trip_id}/items", tag = "trips", request_body = NewItem,
    params(("trip_id" = u64, Path)),
    responses(
        (status = CREATED, body = ItemView),
        (status = NOT_FOUND, body = ApiError),
        (status = UNPROCESSABLE_ENTITY, body = ApiError, description = "day_out_of_range, empty_title, invalid_time, empty_slot or slot_past_trip_end"),
    ))]
async fn add_item(
    State(s): Shared,
    Path(trip_id): Path<u64>,
    Json(body): Json<NewItem>,
) -> Result<(StatusCode, Json<ItemView>), Failure> {
    let mut trips = s.trips.lock().unwrap_or_else(PoisonError::into_inner);
    let trip = trips.get_mut(&trip_id).ok_or(NOT_FOUND)?;
    let day = trip.plan.length().day(body.day)?;
    let item = Item {
        day,
        kind: body.kind.into(),
        title: Title::new(&body.title)?,
        place: body.place_id.and_then(NonZeroU64::new).map(PlaceId),
    };
    let slot = body.slot.map(wire::SlotView::to_domain).transpose()?;
    let id = trip.plan.add(item, slot)?;
    let plan = &trip.plan;
    let added = plan
        .entries()
        .iter()
        .find(|e| e.id == id)
        .ok_or(NOT_FOUND)?;
    Ok((StatusCode::CREATED, Json(entry(plan, added))))
}

/// What is scheduled at an instant: the items in progress and the next items to start.
#[utoipa::path(get, path = "/trips/{trip_id}/now", tag = "trips",
    params(("trip_id" = u64, Path), NowQuery),
    responses(
        (status = OK, body = NowView),
        (status = BAD_REQUEST, body = ApiError, description = "invalid_at"),
        (status = NOT_FOUND, body = ApiError),
    ))]
async fn now(
    State(s): Shared,
    Path(trip_id): Path<u64>,
    Query(q): Query<NowQuery>,
) -> Result<Json<NowView>, Failure> {
    let ts = match q.at {
        Some(at) => at.parse::<Timestamp>().map_err(|_| INVALID_AT)?,
        None => (s.clock)(),
    };
    let local = JST.to_datetime(ts);
    let date = plan_trip_domain::Date::new(
        local.year(),
        u8::try_from(local.month()).map_err(|_| INVALID_AT)?,
        u8::try_from(local.day()).map_err(|_| INVALID_AT)?,
    )
    .map_err(|_| INVALID_AT)?;
    let time = plan_trip_domain::TimeOfDay::new(
        u8::try_from(local.hour()).map_err(|_| INVALID_AT)?,
        u8::try_from(local.minute()).map_err(|_| INVALID_AT)?,
    )
    .map_err(|_| INVALID_AT)?;
    let at = format_instant(date, time);
    let trips = s.trips.lock().unwrap_or_else(PoisonError::into_inner);
    let plan = &trips.get(&trip_id).ok_or(NOT_FOUND)?.plan;
    Ok(Json(match plan.at(date, time) {
        Moment::BeforeTrip => NowView::BeforeTrip { at },
        Moment::AfterTrip => NowView::AfterTrip { at },
        Moment::During { day, current, next } => NowView::DuringTrip {
            at,
            day: day.get(),
            current: current.into_iter().map(|e| entry(plan, e)).collect(),
            next: next.into_iter().map(|e| entry(plan, e)).collect(),
        },
    }))
}

fn parts(state: Arc<AppState>) -> (Router, utoipa::openapi::OpenApi) {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(create_trip))
        .routes(routes!(get_trip))
        .routes(routes!(add_item))
        .routes(routes!(now))
        .with_state(state)
        .split_for_parts()
}

/// The OpenAPI document of every route.
pub fn openapi() -> utoipa::openapi::OpenApi {
    parts(AppState::new(Arc::new(Timestamp::default))).1
}

/// Routes, plus `GET /openapi.json`.
pub fn app(state: Arc<AppState>) -> Router {
    let (router, api) = parts(state);
    router.route(
        "/openapi.json",
        axum::routing::get(move || std::future::ready(Json(api))),
    )
}

#[cfg(test)]
mod spec;
