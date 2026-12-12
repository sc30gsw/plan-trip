//! JSON shapes of the REST API and their mapping to domain types.

use plan_trip_domain::{
    Date, Entry, ItemKind, PlanError, Slot, TimeOfDay, TransportMode, TripMinute,
};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewTrip {
    #[schema(example = "京都")]
    pub title: String,
    /// First day of the trip, `YYYY-MM-DD`.
    #[schema(example = "2026-12-24")]
    pub start_date: String,
    /// Number of days, 1..=60.
    #[schema(example = 3)]
    pub days: u16,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TripView {
    pub id: u64,
    pub title: String,
    #[schema(example = "2026-12-24")]
    pub start_date: String,
    /// Last day of the trip, `YYYY-MM-DD`.
    #[schema(example = "2026-12-26")]
    pub end_date: String,
    pub days: u16,
    pub items: Vec<ItemView>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct NewItem {
    /// 0-based day index within the trip.
    #[schema(example = 0)]
    pub day: u16,
    pub kind: Kind,
    #[schema(example = "清水寺")]
    pub title: String,
    pub place_id: Option<u64>,
    /// Omit for an item without a time; it is never returned by `/now`.
    pub slot: Option<SlotView>,
}

#[derive(Clone, Debug, Serialize, Deserialize, ToSchema)]
pub struct SlotView {
    /// Start time on the item's day in Japan Standard Time, `HH:MM`.
    #[schema(example = "10:00")]
    pub start: String,
    /// Length in minutes, at least 1. May run past midnight, but not past the trip's last day.
    #[schema(example = 90)]
    pub minutes: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    Activity,
    Transport { mode: Mode },
    Lodging,
    Note,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Walk,
    Train,
    Bus,
    Car,
    Flight,
    Ferry,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ItemView {
    pub id: u64,
    pub day: u16,
    pub kind: Kind,
    pub title: String,
    pub place_id: Option<u64>,
    pub slot: Option<SlotView>,
    /// Start as RFC 3339 in `+09:00`; absent without a slot.
    #[schema(example = "2026-12-24T10:00:00+09:00")]
    pub starts_at: Option<String>,
    /// End (exclusive) as RFC 3339 in `+09:00`; absent without a slot.
    #[schema(example = "2026-12-24T11:30:00+09:00")]
    pub ends_at: Option<String>,
}

#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NowQuery {
    /// Instant to ask about, RFC 3339 with an offset, e.g. `2026-12-24T10:30:00+09:00`. Defaults to the server's current time.
    pub at: Option<String>,
}

/// What the trip has scheduled at one instant.
#[derive(Debug, Serialize, ToSchema)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum NowView {
    /// The instant is before 00:00 of the first day.
    BeforeTrip {
        /// The instant asked about, in `+09:00`.
        at: String,
    },
    /// The instant is at or after 24:00 of the last day.
    AfterTrip { at: String },
    DuringTrip {
        at: String,
        /// 0-based day index.
        day: u16,
        /// Items whose slot contains the instant (start inclusive, end exclusive), by start time then id.
        current: Vec<ItemView>,
        /// Items with the earliest start after the instant, by id. Empty when nothing is left.
        next: Vec<ItemView>,
    },
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ApiError {
    #[schema(example = "slot_past_trip_end")]
    pub code: &'static str,
    pub message: &'static str,
}

pub const fn plan_error(e: PlanError) -> ApiError {
    let (code, message) = match e {
        PlanError::InvalidLength => ("invalid_length", "days must be between 1 and 60"),
        PlanError::DayOutOfRange => ("day_out_of_range", "day must be below the trip's days"),
        PlanError::EmptyTitle => ("empty_title", "title must not be blank"),
        PlanError::InvalidTime => ("invalid_time", "time must be HH:MM between 00:00 and 23:59"),
        PlanError::InvalidDate => ("invalid_date", "date must be an existing YYYY-MM-DD"),
        PlanError::EmptySlot => ("empty_slot", "minutes must be at least 1"),
        PlanError::SlotPastTripEnd => (
            "slot_past_trip_end",
            "slot must end by 24:00 of the last day",
        ),
    };
    ApiError { code, message }
}

/// Parses `YYYY-MM-DD`.
pub fn parse_date(s: &str) -> Result<Date, PlanError> {
    let b = s.as_bytes();
    let ok = b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit());
    if !ok {
        return Err(PlanError::InvalidDate);
    }
    let n = |r: std::ops::Range<usize>| s[r].parse::<u16>().map_err(|_| PlanError::InvalidDate);
    Date::new(
        i16::try_from(n(0..4)?).map_err(|_| PlanError::InvalidDate)?,
        u8::try_from(n(5..7)?).map_err(|_| PlanError::InvalidDate)?,
        u8::try_from(n(8..10)?).map_err(|_| PlanError::InvalidDate)?,
    )
}

/// Parses `HH:MM`.
pub fn parse_time(s: &str) -> Result<TimeOfDay, PlanError> {
    let b = s.as_bytes();
    let ok = b.len() == 5
        && b[2] == b':'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 2 || c.is_ascii_digit());
    if !ok {
        return Err(PlanError::InvalidTime);
    }
    let n = |r: std::ops::Range<usize>| s[r].parse::<u8>().map_err(|_| PlanError::InvalidTime);
    TimeOfDay::new(n(0..2)?, n(3..5)?)
}

pub fn format_date(d: Date) -> String {
    format!("{:04}-{:02}-{:02}", d.year(), d.month(), d.day())
}

pub fn format_time(t: TimeOfDay) -> String {
    format!("{:02}:{:02}", t.hour(), t.minute())
}

pub fn format_instant(d: Date, t: TimeOfDay) -> String {
    format!("{}T{}:00+09:00", format_date(d), format_time(t))
}

impl From<Kind> for ItemKind {
    fn from(k: Kind) -> Self {
        match k {
            Kind::Activity => Self::Activity,
            Kind::Lodging => Self::Lodging,
            Kind::Note => Self::Note,
            Kind::Transport { mode } => Self::Transport {
                mode: match mode {
                    Mode::Walk => TransportMode::Walk,
                    Mode::Train => TransportMode::Train,
                    Mode::Bus => TransportMode::Bus,
                    Mode::Car => TransportMode::Car,
                    Mode::Flight => TransportMode::Flight,
                    Mode::Ferry => TransportMode::Ferry,
                },
            },
        }
    }
}

impl From<ItemKind> for Kind {
    fn from(k: ItemKind) -> Self {
        match k {
            ItemKind::Activity => Self::Activity,
            ItemKind::Lodging => Self::Lodging,
            ItemKind::Note => Self::Note,
            ItemKind::Transport { mode } => Self::Transport {
                mode: match mode {
                    TransportMode::Walk => Mode::Walk,
                    TransportMode::Train => Mode::Train,
                    TransportMode::Bus => Mode::Bus,
                    TransportMode::Car => Mode::Car,
                    TransportMode::Flight => Mode::Flight,
                    TransportMode::Ferry => Mode::Ferry,
                },
            },
        }
    }
}

impl SlotView {
    pub fn to_domain(self) -> Result<Slot, PlanError> {
        Slot::new(parse_time(&self.start)?, self.minutes)
    }
}

/// Renders an entry; `civil` maps trip minutes to JST date and time.
pub fn item_view(e: &Entry, civil: impl Fn(TripMinute) -> Option<(Date, TimeOfDay)>) -> ItemView {
    let at = |t| civil(t).map(|(d, tm)| format_instant(d, tm));
    let span = e.span();
    ItemView {
        id: e.id.0.get(),
        day: e.item.day.get(),
        kind: e.item.kind.into(),
        title: e.item.title.as_str().to_owned(),
        place_id: e.item.place.map(|p| p.0.get()),
        slot: e.slot.map(|s| SlotView {
            start: format_time(s.start()),
            minutes: s.minutes(),
        }),
        starts_at: span.and_then(|(s, _)| at(s)),
        ends_at: span.and_then(|(_, end)| at(end)),
    }
}
