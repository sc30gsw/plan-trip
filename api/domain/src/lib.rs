//! Domain model for plan-trip. No I/O, no HTTP, no database.

use std::num::NonZeroU64;

use jiff::Span;
use jiff::civil::{Date, DateTime, Time};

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
    EmptyTitle,
    DateOutOfRange,
    EmptySlot,
    SlotOutOfTrip,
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

/// A trip in Japan local time; no time zone is stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trip {
    pub title: Title,
    pub start: Date,
    pub length: TripLength,
}

impl Trip {
    pub fn new(title: Title, start: Date, length: TripLength) -> Result<Self, PlanError> {
        let trip = Self {
            title,
            start,
            length,
        };
        trip.end()?;
        Ok(trip)
    }

    /// Midnight after the last day.
    fn end(&self) -> Result<DateTime, PlanError> {
        self.start
            .checked_add(Span::new().days(self.length.days()))
            .map(|d| d.to_datetime(Time::midnight()))
            .map_err(|_| PlanError::DateOutOfRange)
    }

    /// The only way to make a `Slot`: `start < end`, both within the trip.
    pub fn slot(&self, start: DateTime, end: DateTime) -> Result<Slot, PlanError> {
        if end <= start {
            return Err(PlanError::EmptySlot);
        }
        if start < self.start.to_datetime(Time::midnight()) || end > self.end()? {
            return Err(PlanError::SlotOutOfTrip);
        }
        Ok(Slot { start, end })
    }
}

/// When an item happens. Items may overlap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    start: DateTime,
    end: DateTime,
}

impl Slot {
    pub const fn start(self) -> DateTime {
        self.start
    }
    pub const fn end(self) -> DateTime {
        self.end
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub slot: Slot,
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

/// Turns a recommended candidate into a plan item at `slot`.
pub fn adopt(candidate: &Candidate, slot: Slot) -> Item {
    Item {
        slot,
        kind: candidate.kind,
        title: candidate.title.clone(),
        place: Some(candidate.id),
    }
}

#[cfg(test)]
mod spec;
