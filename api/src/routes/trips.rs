use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::{
    error::AppError,
    models::{Trip, TripActivity},
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct CreateTripBody {
    pub name: String,
    pub owner_id: String,
    pub start_date: String,
    pub end_date: String,
}

#[derive(Debug, Serialize)]
pub struct TripWithActivities {
    pub trip: Trip,
    pub activities_by_date: HashMap<String, Vec<TripActivity>>,
}

#[derive(Debug, Deserialize)]
pub struct ListTripsQuery {
    pub owner_id: Option<String>,
    pub member_id: Option<String>,
}

pub async fn list_trips(
    State(state): State<AppState>,
    Query(query): Query<ListTripsQuery>,
) -> Result<Json<Vec<Trip>>, AppError> {
    let mut rows = if let Some(owner_id) = query.owner_id {
        state
            .conn
            .query(
                "SELECT id, name, owner_id, start_date, end_date, created_at
                 FROM trips WHERE owner_id = ?1 ORDER BY start_date",
                libsql::params![owner_id],
            )
            .await?
    } else if let Some(member_id) = query.member_id {
        state
            .conn
            .query(
                "SELECT t.id, t.name, t.owner_id, t.start_date, t.end_date, t.created_at
                 FROM trips t
                 JOIN trip_members m ON m.trip_id = t.id
                 WHERE m.user_id = ?1 ORDER BY t.start_date",
                libsql::params![member_id],
            )
            .await?
    } else {
        state
            .conn
            .query(
                "SELECT id, name, owner_id, start_date, end_date, created_at FROM trips ORDER BY start_date",
                libsql::params![],
            )
            .await?
    };

    let mut trips = Vec::new();
    while let Some(row) = rows.next().await? {
        trips.push(Trip {
            id: row.get(0)?,
            name: row.get(1)?,
            owner_id: row.get(2)?,
            start_date: row.get(3)?,
            end_date: row.get(4)?,
            created_at: row.get(5)?,
        });
    }

    Ok(Json(trips))
}

pub async fn create_trip(
    State(state): State<AppState>,
    Json(body): Json<CreateTripBody>,
) -> Result<(StatusCode, Json<Trip>), AppError> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();

    state
        .conn
        .execute(
            "INSERT INTO trips (id, name, owner_id, start_date, end_date, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            libsql::params![
                id.clone(),
                body.name.clone(),
                body.owner_id.clone(),
                body.start_date.clone(),
                body.end_date.clone(),
                now.clone()
            ],
        )
        .await?;

    state
        .conn
        .execute(
            "INSERT INTO trip_members (trip_id, user_id, role, joined_at)
             VALUES (?1, ?2, 'owner', ?3)",
            libsql::params![id.clone(), body.owner_id.clone(), now.clone()],
        )
        .await?;

    let trip = Trip {
        id,
        name: body.name,
        owner_id: body.owner_id,
        start_date: body.start_date,
        end_date: body.end_date,
        created_at: now,
    };

    Ok((StatusCode::CREATED, Json(trip)))
}

pub async fn get_trip(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TripWithActivities>, AppError> {
    let mut rows = state
        .conn
        .query(
            "SELECT id, name, owner_id, start_date, end_date, created_at FROM trips WHERE id = ?1",
            libsql::params![id.clone()],
        )
        .await?;

    let trip = match rows.next().await? {
        Some(row) => Trip {
            id: row.get(0)?,
            name: row.get(1)?,
            owner_id: row.get(2)?,
            start_date: row.get(3)?,
            end_date: row.get(4)?,
            created_at: row.get(5)?,
        },
        None => return Err(AppError::NotFound(format!("Trip {} not found", id))),
    };

    let mut act_rows = state
        .conn
        .query(
            "SELECT id, trip_id, date, title, description, created_by, sort_order, created_at
             FROM trip_activities WHERE trip_id = ?1 ORDER BY date, sort_order",
            libsql::params![id],
        )
        .await?;

    let mut activities_by_date: HashMap<String, Vec<TripActivity>> = HashMap::new();
    while let Some(row) = act_rows.next().await? {
        let activity = TripActivity {
            id: row.get(0)?,
            trip_id: row.get(1)?,
            date: row.get(2)?,
            title: row.get(3)?,
            description: row.get(4)?,
            created_by: row.get(5)?,
            sort_order: row.get(6)?,
            created_at: row.get(7)?,
        };
        activities_by_date
            .entry(activity.date.clone())
            .or_default()
            .push(activity);
    }

    Ok(Json(TripWithActivities {
        trip,
        activities_by_date,
    }))
}
