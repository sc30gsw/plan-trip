use std::num::NonZeroU64;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use jiff::civil::{Date, DateTime};
use plan_trip_domain::{
    Item, ItemId, ItemKind, PlaceId, PlanError, Title, TransportMode, Trip, TripId, TripLength,
    Version,
};
use serde::{Deserialize, Serialize};
use utoipa::{OpenApi, ToSchema};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use plan_trip_store::{Store, StoreError, Stored, Update};

#[derive(OpenApi)]
#[openapi(info(
    title = "plan-trip",
    description = "REST API for planning trips with shared, versioned itineraries."
))]
struct ApiDoc;

fn routes() -> OpenApiRouter<Store> {
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(create_trip))
        .routes(routes!(get_trip))
        .routes(routes!(add_item))
        .routes(routes!(update_item))
}

pub fn openapi() -> utoipa::openapi::OpenApi {
    routes().split_for_parts().1
}

pub fn router(store: Store) -> Router {
    let (router, api) = routes().with_state(store).split_for_parts();
    let api = Json(api);
    router.route(
        "/openapi.json",
        get(move || std::future::ready(api.clone())),
    )
}

#[derive(Deserialize, ToSchema)]
pub struct NewTrip {
    pub title: String,
    #[schema(format = Date, example = "2026-12-24")]
    pub start_date: String,
    pub days: i64,
}

#[derive(Serialize, ToSchema)]
pub struct TripBody {
    pub id: u64,
    pub title: String,
    #[schema(value_type = String, format = Date, example = "2026-12-24")]
    pub start_date: Date,
    pub days: u16,
    pub version: u64,
}

#[derive(Serialize, ToSchema)]
pub struct TripWithItems {
    #[serde(flatten)]
    pub trip: TripBody,
    pub items: Vec<ItemBody>,
}

#[derive(Deserialize, ToSchema)]
pub struct NewItem {
    #[schema(example = "2026-12-24T09:00:00")]
    pub starts_at: String,
    #[schema(example = "2026-12-24T10:30:00")]
    pub ends_at: String,
    pub kind: Kind,
    pub title: String,
    pub place_id: Option<i64>,
}

#[derive(Deserialize, ToSchema)]
pub struct ItemUpdate {
    #[serde(flatten)]
    pub item: NewItem,
    pub version: u64,
}

#[derive(Serialize, ToSchema)]
pub struct ItemBody {
    pub id: u64,
    #[schema(value_type = String, example = "2026-12-24T09:00:00")]
    pub starts_at: DateTime,
    #[schema(value_type = String, example = "2026-12-24T10:30:00")]
    pub ends_at: DateTime,
    pub kind: Kind,
    pub title: String,
    pub place_id: Option<u64>,
    pub version: u64,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    Activity,
    Transport { mode: Mode },
    Lodging,
    Note,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Walk,
    Train,
    Bus,
    Car,
    Flight,
    Ferry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidBody,
    InvalidDate,
    InvalidDatetime,
    InvalidPlaceId,
    InvalidLength,
    EmptyTitle,
    DateOutOfRange,
    EmptySlot,
    SlotOutOfTrip,
}

#[derive(Serialize, ToSchema)]
pub struct ErrorBody {
    pub error: ErrorCode,
}

#[derive(Serialize, ToSchema)]
pub struct ConflictBody {
    pub current_version: u64,
}

pub enum ApiError {
    Invalid(ErrorCode),
    NotFound,
    Conflict(Version),
    Store(StoreError),
}

impl From<PlanError> for ApiError {
    fn from(e: PlanError) -> Self {
        Self::Invalid(match e {
            PlanError::InvalidLength => ErrorCode::InvalidLength,
            PlanError::EmptyTitle => ErrorCode::EmptyTitle,
            PlanError::DateOutOfRange => ErrorCode::DateOutOfRange,
            PlanError::EmptySlot => ErrorCode::EmptySlot,
            PlanError::SlotOutOfTrip => ErrorCode::SlotOutOfTrip,
        })
    }
}

impl From<JsonRejection> for ApiError {
    fn from(_: JsonRejection) -> Self {
        Self::Invalid(ErrorCode::InvalidBody)
    }
}

impl From<StoreError> for ApiError {
    fn from(e: StoreError) -> Self {
        Self::Store(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        match self {
            Self::Invalid(error) => {
                (StatusCode::UNPROCESSABLE_ENTITY, Json(ErrorBody { error })).into_response()
            }
            Self::NotFound => StatusCode::NOT_FOUND.into_response(),
            Self::Conflict(current) => (
                StatusCode::CONFLICT,
                Json(ConflictBody {
                    current_version: current.0,
                }),
            )
                .into_response(),
            Self::Store(e) => {
                eprintln!("store error: {e:?}");
                StatusCode::INTERNAL_SERVER_ERROR.into_response()
            }
        }
    }
}

#[utoipa::path(
    post,
    path = "/trips",
    request_body = NewTrip,
    responses(
        (status = CREATED, body = TripBody),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody),
    ),
)]
async fn create_trip(
    State(store): State<Store>,
    body: Result<Json<NewTrip>, JsonRejection>,
) -> Result<(StatusCode, Json<TripBody>), ApiError> {
    let Json(body) = body?;
    let days = u16::try_from(body.days).map_err(|_| PlanError::InvalidLength)?;
    let trip = Trip::new(
        Title::new(&body.title)?,
        body.start_date
            .parse()
            .map_err(|_| ApiError::Invalid(ErrorCode::InvalidDate))?,
        TripLength::new(days)?,
    )?;
    let saved = store.create_trip(trip).await?;
    Ok((StatusCode::CREATED, Json(trip_body(&saved))))
}

#[utoipa::path(
    get,
    path = "/trips/{trip_id}",
    params(("trip_id" = i64, Path)),
    responses(
        (status = OK, body = TripWithItems),
        (status = NOT_FOUND),
    ),
)]
async fn get_trip(
    State(store): State<Store>,
    Path(trip_id): Path<i64>,
) -> Result<Json<TripWithItems>, ApiError> {
    let trip = load_trip(&store, trip_id).await?;
    let items = store.items(&trip).await?;
    Ok(Json(TripWithItems {
        trip: trip_body(&trip),
        items: items.iter().map(item_body).collect(),
    }))
}

#[utoipa::path(
    post,
    path = "/trips/{trip_id}/items",
    params(("trip_id" = i64, Path)),
    request_body = NewItem,
    responses(
        (status = CREATED, body = ItemBody),
        (status = NOT_FOUND),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody),
    ),
)]
async fn add_item(
    State(store): State<Store>,
    Path(trip_id): Path<i64>,
    body: Result<Json<NewItem>, JsonRejection>,
) -> Result<(StatusCode, Json<ItemBody>), ApiError> {
    let Json(body) = body?;
    let trip = load_trip(&store, trip_id).await?;
    let item = parse_item(&trip.value, body)?;
    let saved = store.add_item(trip.id, item).await?;
    Ok((StatusCode::CREATED, Json(item_body(&saved))))
}

#[utoipa::path(
    put,
    path = "/trips/{trip_id}/items/{item_id}",
    params(("trip_id" = i64, Path), ("item_id" = i64, Path)),
    request_body = ItemUpdate,
    responses(
        (status = OK, body = ItemBody),
        (status = NOT_FOUND),
        (status = CONFLICT, body = ConflictBody),
        (status = UNPROCESSABLE_ENTITY, body = ErrorBody),
    ),
)]
async fn update_item(
    State(store): State<Store>,
    Path((trip_id, item_id)): Path<(i64, i64)>,
    body: Result<Json<ItemUpdate>, JsonRejection>,
) -> Result<Json<ItemBody>, ApiError> {
    let Json(body) = body?;
    let trip = load_trip(&store, trip_id).await?;
    let id = ItemId(positive(item_id).ok_or(ApiError::NotFound)?);
    let item = parse_item(&trip.value, body.item)?;
    match store
        .update_item(trip.id, id, Version(body.version), &item)
        .await?
    {
        Update::Done(version) => Ok(Json(item_body(&Stored {
            id,
            version,
            value: item,
        }))),
        Update::Stale(current) => Err(ApiError::Conflict(current)),
        Update::Missing => Err(ApiError::NotFound),
    }
}

fn positive(raw: i64) -> Option<NonZeroU64> {
    u64::try_from(raw).ok().and_then(NonZeroU64::new)
}

async fn load_trip(store: &Store, raw: i64) -> Result<Stored<TripId, Trip>, ApiError> {
    let id = TripId(positive(raw).ok_or(ApiError::NotFound)?);
    store.trip(id).await?.ok_or(ApiError::NotFound)
}

fn parse_datetime(raw: &str) -> Result<DateTime, ApiError> {
    raw.parse()
        .map_err(|_| ApiError::Invalid(ErrorCode::InvalidDatetime))
}

fn parse_item(trip: &Trip, body: NewItem) -> Result<Item, ApiError> {
    let slot = trip.slot(
        parse_datetime(&body.starts_at)?,
        parse_datetime(&body.ends_at)?,
    )?;
    let place = match body.place_id {
        None => None,
        Some(raw) => Some(PlaceId(
            positive(raw).ok_or(ApiError::Invalid(ErrorCode::InvalidPlaceId))?,
        )),
    };
    Ok(Item {
        slot,
        kind: body.kind.into(),
        title: Title::new(&body.title)?,
        place,
    })
}

fn trip_body(s: &Stored<TripId, Trip>) -> TripBody {
    TripBody {
        id: s.id.0.get(),
        title: s.value.title.as_str().to_owned(),
        start_date: s.value.start,
        days: s.value.length.days(),
        version: s.version.0,
    }
}

fn item_body(s: &Stored<ItemId, Item>) -> ItemBody {
    ItemBody {
        id: s.id.0.get(),
        starts_at: s.value.slot.start(),
        ends_at: s.value.slot.end(),
        kind: s.value.kind.into(),
        title: s.value.title.as_str().to_owned(),
        place_id: s.value.place.map(|p| p.0.get()),
        version: s.version.0,
    }
}

impl From<Kind> for ItemKind {
    fn from(k: Kind) -> Self {
        match k {
            Kind::Activity => Self::Activity,
            Kind::Transport { mode } => Self::Transport { mode: mode.into() },
            Kind::Lodging => Self::Lodging,
            Kind::Note => Self::Note,
        }
    }
}

impl From<ItemKind> for Kind {
    fn from(k: ItemKind) -> Self {
        match k {
            ItemKind::Activity => Self::Activity,
            ItemKind::Transport { mode } => Self::Transport { mode: mode.into() },
            ItemKind::Lodging => Self::Lodging,
            ItemKind::Note => Self::Note,
        }
    }
}

impl From<Mode> for TransportMode {
    fn from(m: Mode) -> Self {
        match m {
            Mode::Walk => Self::Walk,
            Mode::Train => Self::Train,
            Mode::Bus => Self::Bus,
            Mode::Car => Self::Car,
            Mode::Flight => Self::Flight,
            Mode::Ferry => Self::Ferry,
        }
    }
}

impl From<TransportMode> for Mode {
    fn from(m: TransportMode) -> Self {
        match m {
            TransportMode::Walk => Self::Walk,
            TransportMode::Train => Self::Train,
            TransportMode::Bus => Self::Bus,
            TransportMode::Car => Self::Car,
            TransportMode::Flight => Self::Flight,
            TransportMode::Ferry => Self::Ferry,
        }
    }
}
