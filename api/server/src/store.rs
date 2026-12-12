//! The only code that touches turso. Maps rows to domain types and back.

use std::fmt;
use std::num::NonZeroU64;

use jiff::civil::{Date, DateTime};
use plan_trip_domain::{
    Item, ItemId, ItemKind, PlaceId, Title, TransportMode, Trip, TripId, TripLength, Version,
};
use turso::{Builder, Connection, Database, Row, Value};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS trips (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    start_date TEXT NOT NULL,
    days INTEGER NOT NULL,
    version INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS items (
    id INTEGER PRIMARY KEY,
    trip_id INTEGER NOT NULL REFERENCES trips(id),
    starts_at TEXT NOT NULL,
    ends_at TEXT NOT NULL,
    kind TEXT NOT NULL,
    transport_mode TEXT NULL,
    title TEXT NOT NULL,
    place_id INTEGER NULL,
    version INTEGER NOT NULL DEFAULT 0
);
";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stored<I, T> {
    pub id: I,
    pub version: Version,
    pub value: T,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Update {
    Done(Version),
    Stale(Version),
    Missing,
}

#[derive(Debug)]
pub enum StoreError {
    Db(turso::Error),
    /// A stored value no longer parses into its domain type.
    BadRow(&'static str),
}

impl From<turso::Error> for StoreError {
    fn from(e: turso::Error) -> Self {
        Self::Db(e)
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Db(e) => write!(f, "database: {e}"),
            Self::BadRow(column) => write!(f, "unreadable row value in {column}"),
        }
    }
}

impl std::error::Error for StoreError {}

#[derive(Clone)]
pub struct Store {
    db: Database,
}

impl Store {
    /// Opens a local database file (or `:memory:`) and creates missing tables.
    pub async fn open(path: &str) -> Result<Self, StoreError> {
        let db = Builder::new_local(path).build().await?;
        db.connect()?.execute_batch(SCHEMA).await?;
        Ok(Self { db })
    }

    fn conn(&self) -> Result<Connection, StoreError> {
        Ok(self.db.connect()?)
    }

    pub async fn create_trip(&self, trip: Trip) -> Result<Stored<TripId, Trip>, StoreError> {
        let mut rows = self
            .conn()?
            .query(
                "INSERT INTO trips (title, start_date, days) VALUES (?1, ?2, ?3) RETURNING id, version",
                (
                    trip.title.as_str(),
                    trip.start.to_string(),
                    trip.length.days(),
                ),
            )
            .await?;
        let row = rows.next().await?.ok_or(StoreError::BadRow("trips"))?;
        Ok(Stored {
            id: TripId(nonzero(&row, 0, "trips.id")?),
            version: Version(row.get(1)?),
            value: trip,
        })
    }

    pub async fn trip(&self, id: TripId) -> Result<Option<Stored<TripId, Trip>>, StoreError> {
        let mut rows = self
            .conn()?
            .query(
                "SELECT title, start_date, days, version FROM trips WHERE id = ?1",
                (id.0.get(),),
            )
            .await?;
        let Some(row) = rows.next().await? else {
            return Ok(None);
        };
        let title =
            Title::new(&row.get::<String>(0)?).map_err(|_| StoreError::BadRow("trips.title"))?;
        let start: Date = row
            .get::<String>(1)?
            .parse()
            .map_err(|_| StoreError::BadRow("trips.start_date"))?;
        let length = u16::try_from(row.get::<u32>(2)?)
            .ok()
            .and_then(|d| TripLength::new(d).ok())
            .ok_or(StoreError::BadRow("trips.days"))?;
        let trip = Trip::new(title, start, length).map_err(|_| StoreError::BadRow("trips"))?;
        Ok(Some(Stored {
            id,
            version: Version(row.get(3)?),
            value: trip,
        }))
    }

    /// Items of `trip`, ordered by start time, then id.
    pub async fn items(
        &self,
        trip: &Stored<TripId, Trip>,
    ) -> Result<Vec<Stored<ItemId, Item>>, StoreError> {
        let mut rows = self
            .conn()?
            .query(
                "SELECT id, version, starts_at, ends_at, kind, transport_mode, title, place_id
                 FROM items WHERE trip_id = ?1 ORDER BY starts_at, id",
                (trip.id.0.get(),),
            )
            .await?;
        let mut items = Vec::new();
        while let Some(row) = rows.next().await? {
            items.push(Stored {
                id: ItemId(nonzero(&row, 0, "items.id")?),
                version: Version(row.get(1)?),
                value: item_from_row(&trip.value, &row)?,
            });
        }
        Ok(items)
    }

    pub async fn add_item(
        &self,
        trip: TripId,
        item: Item,
    ) -> Result<Stored<ItemId, Item>, StoreError> {
        let (kind, mode) = kind_columns(item.kind);
        let mut rows = self
            .conn()?
            .query(
                "INSERT INTO items (trip_id, starts_at, ends_at, kind, transport_mode, title, place_id)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7) RETURNING id, version",
                (
                    trip.0.get(),
                    item.slot.start().to_string(),
                    item.slot.end().to_string(),
                    kind,
                    mode,
                    item.title.as_str(),
                    place_value(item.place),
                ),
            )
            .await?;
        let row = rows.next().await?.ok_or(StoreError::BadRow("items"))?;
        Ok(Stored {
            id: ItemId(nonzero(&row, 0, "items.id")?),
            version: Version(row.get(1)?),
            value: item,
        })
    }

    /// Compare-and-set on `version`: writes only when the row still has `read`.
    pub async fn update_item(
        &self,
        trip: TripId,
        id: ItemId,
        read: Version,
        item: &Item,
    ) -> Result<Update, StoreError> {
        let conn = self.conn()?;
        // A version past i64::MAX matches no row, so it skips straight to the conflict lookup.
        if let Ok(read) = i64::try_from(read.0) {
            let (kind, mode) = kind_columns(item.kind);
            let mut rows = conn
                .query(
                    "UPDATE items SET starts_at = ?1, ends_at = ?2, kind = ?3, transport_mode = ?4,
                         title = ?5, place_id = ?6, version = version + 1
                     WHERE id = ?7 AND trip_id = ?8 AND version = ?9 RETURNING version",
                    (
                        item.slot.start().to_string(),
                        item.slot.end().to_string(),
                        kind,
                        mode,
                        item.title.as_str(),
                        place_value(item.place),
                        id.0.get(),
                        trip.0.get(),
                        read,
                    ),
                )
                .await?;
            if let Some(row) = rows.next().await? {
                return Ok(Update::Done(Version(row.get(0)?)));
            }
        }
        let mut rows = conn
            .query(
                "SELECT version FROM items WHERE id = ?1 AND trip_id = ?2",
                (id.0.get(), trip.0.get()),
            )
            .await?;
        Ok(match rows.next().await? {
            Some(row) => Update::Stale(Version(row.get(0)?)),
            None => Update::Missing,
        })
    }
}

fn nonzero(row: &Row, idx: usize, column: &'static str) -> Result<NonZeroU64, StoreError> {
    NonZeroU64::new(row.get(idx)?).ok_or(StoreError::BadRow(column))
}

fn place_value(place: Option<PlaceId>) -> turso::Result<Value> {
    place.map_or(Ok(Value::Null), |p| Value::try_from(p.0.get()))
}

fn datetime(row: &Row, idx: usize, column: &'static str) -> Result<DateTime, StoreError> {
    row.get::<String>(idx)?
        .parse()
        .map_err(|_| StoreError::BadRow(column))
}

fn item_from_row(trip: &Trip, row: &Row) -> Result<Item, StoreError> {
    let slot = trip
        .slot(
            datetime(row, 2, "items.starts_at")?,
            datetime(row, 3, "items.ends_at")?,
        )
        .map_err(|_| StoreError::BadRow("items.starts_at"))?;
    let kind = kind_from_columns(
        &row.get::<String>(4)?,
        row.get::<Option<String>>(5)?.as_deref(),
    )
    .ok_or(StoreError::BadRow("items.kind"))?;
    let title =
        Title::new(&row.get::<String>(6)?).map_err(|_| StoreError::BadRow("items.title"))?;
    let place = match row.get::<Option<u64>>(7)? {
        None => None,
        Some(p) => Some(PlaceId(
            NonZeroU64::new(p).ok_or(StoreError::BadRow("items.place_id"))?,
        )),
    };
    Ok(Item {
        slot,
        kind,
        title,
        place,
    })
}

fn kind_columns(kind: ItemKind) -> (&'static str, Option<&'static str>) {
    match kind {
        ItemKind::Activity => ("activity", None),
        ItemKind::Transport { mode } => ("transport", Some(mode_name(mode))),
        ItemKind::Lodging => ("lodging", None),
        ItemKind::Note => ("note", None),
    }
}

fn kind_from_columns(kind: &str, mode: Option<&str>) -> Option<ItemKind> {
    match (kind, mode) {
        ("activity", None) => Some(ItemKind::Activity),
        ("transport", Some(mode)) => mode_from_name(mode).map(|mode| ItemKind::Transport { mode }),
        ("lodging", None) => Some(ItemKind::Lodging),
        ("note", None) => Some(ItemKind::Note),
        _ => None,
    }
}

fn mode_name(mode: TransportMode) -> &'static str {
    match mode {
        TransportMode::Walk => "walk",
        TransportMode::Train => "train",
        TransportMode::Bus => "bus",
        TransportMode::Car => "car",
        TransportMode::Flight => "flight",
        TransportMode::Ferry => "ferry",
    }
}

fn mode_from_name(name: &str) -> Option<TransportMode> {
    match name {
        "walk" => Some(TransportMode::Walk),
        "train" => Some(TransportMode::Train),
        "bus" => Some(TransportMode::Bus),
        "car" => Some(TransportMode::Car),
        "flight" => Some(TransportMode::Flight),
        "ferry" => Some(TransportMode::Ferry),
        _ => None,
    }
}
