//! Domain model for plan-trip. No I/O, no HTTP, no database.

use std::num::{NonZeroU16, NonZeroU64};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct UserId(pub NonZeroU64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TripId(pub NonZeroU64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ItemId(pub NonZeroU64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlaceId(pub NonZeroU64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Owner,
    Editor,
    Viewer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    View,
    EditPlan,
    ManageMembers,
    DeleteTrip,
}

pub const fn allows(role: Role, action: Action) -> bool {
    match (role, action) {
        (Role::Owner, _) => true,
        (Role::Editor, Action::View | Action::EditPlan) => true,
        (Role::Editor, Action::ManageMembers | Action::DeleteTrip) => false,
        (Role::Viewer, Action::View) => true,
        (Role::Viewer, Action::EditPlan | Action::ManageMembers | Action::DeleteTrip) => false,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub user: UserId,
    pub role: Role,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberError {
    LastOwner,
    NotMember,
}

/// Members of one trip. Invariant: at least one Owner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Members(Vec<Member>);

impl Members {
    pub fn new(owner: UserId) -> Self {
        Self(vec![Member {
            user: owner,
            role: Role::Owner,
        }])
    }

    pub fn role_of(&self, user: UserId) -> Option<Role> {
        self.0.iter().find(|m| m.user == user).map(|m| m.role)
    }

    pub fn set_role(&mut self, user: UserId, role: Role) -> Result<(), MemberError> {
        let owners = self.0.iter().filter(|m| m.role == Role::Owner).count();
        let member = self.0.iter_mut().find(|m| m.user == user);
        match member {
            None => {
                self.0.push(Member { user, role });
                Ok(())
            }
            Some(m) if m.role == Role::Owner && role != Role::Owner && owners == 1 => {
                Err(MemberError::LastOwner)
            }
            Some(m) => {
                m.role = role;
                Ok(())
            }
        }
    }

    pub fn remove(&mut self, user: UserId) -> Result<(), MemberError> {
        let owners = self.0.iter().filter(|m| m.role == Role::Owner).count();
        let idx = self
            .0
            .iter()
            .position(|m| m.user == user)
            .ok_or(MemberError::NotMember)?;
        if self.0[idx].role == Role::Owner && owners == 1 {
            return Err(MemberError::LastOwner);
        }
        self.0.remove(idx);
        Ok(())
    }
}

/// Number of days in a trip: 1..=MAX_TRIP_DAYS.
pub const MAX_TRIP_DAYS: u16 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TripLength(u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanError {
    InvalidLength,
    DayOutOfRange,
    EmptyTitle,
    InvalidTime,
    InvalidDate,
    EmptySlot,
    SlotPastTripEnd,
}

impl TripLength {
    pub fn new(days: u16) -> Result<Self, PlanError> {
        if (1..=MAX_TRIP_DAYS).contains(&days) {
            Ok(Self(days))
        } else {
            Err(PlanError::InvalidLength)
        }
    }
    pub const fn days(self) -> u16 {
        self.0
    }
    /// Day index is 0-based and must be below the trip length.
    pub fn day(self, index: u16) -> Result<DayIndex, PlanError> {
        if index < self.0 {
            Ok(DayIndex(index))
        } else {
            Err(PlanError::DayOutOfRange)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DayIndex(u16);

impl DayIndex {
    pub const fn get(self) -> u16 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportMode {
    Walk,
    Train,
    Bus,
    Car,
    Flight,
    Ferry,
}

/// What a plan item is. Closed set; external bookings are a separate entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemKind {
    Activity,
    Transport { mode: TransportMode },
    Lodging,
    Note,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Title(String);

impl Title {
    pub fn new(s: &str) -> Result<Self, PlanError> {
        let t = s.trim();
        if t.is_empty() {
            Err(PlanError::EmptyTitle)
        } else {
            Ok(Self(t.to_owned()))
        }
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub day: DayIndex,
    pub kind: ItemKind,
    pub title: Title,
    pub place: Option<PlaceId>,
}

/// Row version for optimistic concurrency.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub current: Version,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Versioned<T> {
    pub value: T,
    pub version: Version,
}

impl<T> Versioned<T> {
    pub const fn new(value: T) -> Self {
        Self {
            value,
            version: Version(0),
        }
    }

    /// Applies `value` only when `expected` equals the current version.
    pub fn update(&mut self, expected: Version, value: T) -> Result<Version, Conflict> {
        if expected != self.version {
            return Err(Conflict {
                current: self.version,
            });
        }
        self.value = value;
        self.version = Version(self.version.0 + 1);
        Ok(self.version)
    }
}

/// JIS X 0401 prefecture code, 1..=47. The catalog covers Japan only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Prefecture(u8);

impl Prefecture {
    pub fn new(code: u8) -> Option<Self> {
        (1..=47).contains(&code).then_some(Self(code))
    }
    pub const fn code(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    Destination,
    Place,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub id: PlaceId,
    pub subject: Subject,
    pub prefecture: Prefecture,
    pub title: Title,
    pub kind: ItemKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Budget {
    Low,
    Mid,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    Relaxed,
    Balanced,
    Packed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preference {
    pub budget: Budget,
    pub pace: Pace,
    pub interests: Vec<String>,
}

/// Upper bound of options sent to one Jev Choice call. Conservative: the documented limit is unverified.
pub const MAX_CHOICES: usize = 8;

/// Keeps candidates in `prefecture`, in catalog order, at most MAX_CHOICES.
pub fn shortlist(catalog: &[Candidate], prefecture: Prefecture) -> Vec<Candidate> {
    catalog
        .iter()
        .filter(|c| c.prefecture == prefecture)
        .take(MAX_CHOICES)
        .cloned()
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RankError {
    LengthMismatch,
    NotAProbability,
}

/// Orders candidates by Jev Choice probability, highest first; ties by PlaceId ascending.
pub fn rank(
    candidates: Vec<Candidate>,
    probabilities: &[f64],
) -> Result<Vec<Candidate>, RankError> {
    if candidates.len() != probabilities.len() {
        return Err(RankError::LengthMismatch);
    }
    if probabilities.iter().any(|p| !(0.0..=1.0).contains(p)) {
        return Err(RankError::NotAProbability);
    }
    let mut pairs: Vec<(Candidate, f64)> = candidates
        .into_iter()
        .zip(probabilities.iter().copied())
        .collect();
    pairs.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.id.cmp(&b.0.id)));
    Ok(pairs.into_iter().map(|(c, _)| c).collect())
}

/// Turns a recommended candidate into a plan item on `day`.
pub fn adopt(candidate: &Candidate, day: DayIndex) -> Item {
    Item {
        day,
        kind: candidate.kind,
        title: candidate.title.clone(),
        place: Some(candidate.id),
    }
}

// ---------------------------------------------------------------- schedule

pub const MINUTES_PER_DAY: u16 = 1440;

/// Wall-clock time in Japan Standard Time, 00:00..=23:59.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimeOfDay(u16);

impl TimeOfDay {
    pub fn new(hour: u8, minute: u8) -> Result<Self, PlanError> {
        if hour < 24 && minute < 60 {
            Ok(Self(u16::from(hour) * 60 + u16::from(minute)))
        } else {
            Err(PlanError::InvalidTime)
        }
    }
    pub const fn hour(self) -> u8 {
        (self.0 / 60) as u8
    }
    pub const fn minute(self) -> u8 {
        (self.0 % 60) as u8
    }
    pub const fn minutes_since_midnight(self) -> u16 {
        self.0
    }
}

/// Civil date in the proleptic Gregorian calendar, years 1..=9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i16,
    month: u8,
    day: u8,
}

const fn is_leap(year: i16) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

const fn days_in_month(year: i16, month: u8) -> u8 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl Date {
    pub fn new(year: i16, month: u8, day: u8) -> Result<Self, PlanError> {
        if (1..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=days_in_month(year, month)).contains(&day)
        {
            Ok(Self { year, month, day })
        } else {
            Err(PlanError::InvalidDate)
        }
    }
    pub const fn year(self) -> i16 {
        self.year
    }
    pub const fn month(self) -> u8 {
        self.month
    }
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Days since 1970-01-01 (H. Hinnant's days_from_civil, years >= 1 only).
    fn epoch_days(self) -> i32 {
        let m = i32::from(self.month);
        let y = i32::from(self.year) - i32::from(m <= 2);
        let era = y / 400;
        let yoe = y - era * 400;
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * mp + 2) / 5 + i32::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// Inverse of `epoch_days` (H. Hinnant's civil_from_days), for results in years 1..=9999.
    fn from_epoch_days(days: i32) -> Option<Self> {
        let z = days + 719_468;
        let era = z / 146_097;
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = doy - (153 * mp + 2) / 5 + 1;
        let month = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = yoe + era * 400 + i32::from(month <= 2);
        Self::new(
            i16::try_from(year).ok()?,
            u8::try_from(month).ok()?,
            u8::try_from(day).ok()?,
        )
        .ok()
    }

    /// The date `days` days later, or None past 9999-12-31.
    pub fn add_days(self, days: u16) -> Option<Self> {
        Self::from_epoch_days(self.epoch_days() + i32::from(days))
    }

    /// Signed number of days from `earlier` to `self`.
    pub fn days_since(self, earlier: Self) -> i32 {
        self.epoch_days() - earlier.epoch_days()
    }
}

/// Minutes since 00:00 of the first trip day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TripMinute(pub u32);

/// When an item takes place: a start time on the item's day and a length of at least one minute.
/// It may run past midnight into later days of the trip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    start: TimeOfDay,
    minutes: NonZeroU16,
}

impl Slot {
    pub fn new(start: TimeOfDay, minutes: u16) -> Result<Self, PlanError> {
        NonZeroU16::new(minutes)
            .map(|minutes| Self { start, minutes })
            .ok_or(PlanError::EmptySlot)
    }
    pub const fn start(self) -> TimeOfDay {
        self.start
    }
    pub const fn minutes(self) -> u16 {
        self.minutes.get()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub id: ItemId,
    pub item: Item,
    pub slot: Option<Slot>,
}

impl Entry {
    /// Half-open interval [start, end) in trip minutes, when the item has a slot.
    pub fn span(&self) -> Option<(TripMinute, TripMinute)> {
        self.slot.map(|s| {
            let start = u32::from(self.item.day.get()) * u32::from(MINUTES_PER_DAY)
                + u32::from(s.start.minutes_since_midnight());
            (
                TripMinute(start),
                TripMinute(start + u32::from(s.minutes())),
            )
        })
    }
}

/// What is going on at one instant relative to a trip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Moment<'a> {
    BeforeTrip,
    AfterTrip,
    During {
        day: DayIndex,
        /// Items whose slot contains the instant, by start then ItemId.
        current: Vec<&'a Entry>,
        /// Items with the earliest start after the instant, by ItemId.
        next: Vec<&'a Entry>,
    },
}

/// A trip's days and its items. Times are Japan Standard Time.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    start: Date,
    length: TripLength,
    entries: Vec<Entry>,
}

impl Plan {
    /// Fails with InvalidDate when the day after the last trip day is past 9999-12-31.
    pub fn new(start: Date, length: TripLength) -> Result<Self, PlanError> {
        start
            .add_days(length.days())
            .ok_or(PlanError::InvalidDate)?;
        Ok(Self {
            start,
            length,
            entries: Vec::new(),
        })
    }
    pub const fn start(&self) -> Date {
        self.start
    }
    pub const fn length(&self) -> TripLength {
        self.length
    }
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// Adds an item; ids count up from 1 in insertion order.
    pub fn add(&mut self, item: Item, slot: Option<Slot>) -> Result<ItemId, PlanError> {
        if item.day.get() >= self.length.days() {
            return Err(PlanError::DayOutOfRange);
        }
        let id = ItemId(NonZeroU64::MIN.saturating_add(self.entries.len() as u64));
        let entry = Entry { id, item, slot };
        let trip_end = u32::from(self.length.days()) * u32::from(MINUTES_PER_DAY);
        if entry.span().is_some_and(|(_, end)| end.0 > trip_end) {
            return Err(PlanError::SlotPastTripEnd);
        }
        self.entries.push(entry);
        Ok(id)
    }

    /// The civil date and time of a trip minute. Total for every minute up to the trip end.
    pub fn civil(&self, t: TripMinute) -> Option<(Date, TimeOfDay)> {
        let per_day = u32::from(MINUTES_PER_DAY);
        let date = self.start.add_days(u16::try_from(t.0 / per_day).ok()?)?;
        let rest = t.0 % per_day;
        let time =
            TimeOfDay::new(u8::try_from(rest / 60).ok()?, u8::try_from(rest % 60).ok()?).ok()?;
        Some((date, time))
    }

    /// What the trip has scheduled at `time` on `date`.
    pub fn at(&self, date: Date, time: TimeOfDay) -> Moment<'_> {
        let offset = date.days_since(self.start);
        let Ok(index) = u16::try_from(offset) else {
            return Moment::BeforeTrip;
        };
        let Ok(day) = self.length.day(index) else {
            return Moment::AfterTrip;
        };
        let t = u32::from(index) * u32::from(MINUTES_PER_DAY)
            + u32::from(time.minutes_since_midnight());
        let spans = self
            .entries
            .iter()
            .filter_map(|e| e.span().map(|(start, end)| (e, start.0, end.0)));
        let mut current: Vec<(&Entry, u32)> = spans
            .clone()
            .filter(|&(_, start, end)| start <= t && t < end)
            .map(|(e, start, _)| (e, start))
            .collect();
        current.sort_by_key(|&(e, start)| (start, e.id));
        let next_start = spans
            .clone()
            .map(|(_, start, _)| start)
            .filter(|&s| s > t)
            .min();
        let mut next: Vec<&Entry> = spans
            .filter(|&(_, start, _)| Some(start) == next_start)
            .map(|(e, _, _)| e)
            .collect();
        next.sort_by_key(|e| e.id);
        Moment::During {
            day,
            current: current.into_iter().map(|(e, _)| e).collect(),
            next,
        }
    }
}

#[cfg(test)]
mod spec;
