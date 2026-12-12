use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::{
    error::AppError,
    models::TripActivity,
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct DateQuery {
    pub date: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateActivityBody {
    pub date: String,
    pub title: String,
    pub description: Option<String>,
    pub sort_order: Option<i64>,
    pub created_by: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateActivityBody {
    pub title: Option<String>,
    pub description: Option<String>,
    pub sort_order: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct DeleteResponse {
    pub deleted: bool,
}

pub async fn list_activities(
    State(state): State<AppState>,
    Path(trip_id): Path<String>,
    Query(query): Query<DateQuery>,
) -> Result<Json<Vec<TripActivity>>, AppError> {
    let mut rows = state
        .conn
        .query(
            "SELECT id, trip_id, date, title, description, created_by, sort_order, created_at
             FROM trip_activities
             WHERE trip_id = ?1 AND date = ?2
             ORDER BY sort_order",
            libsql::params![trip_id, query.date],
        )
        .await?;

    let mut activities = Vec::new();
    while let Some(row) = rows.next().await? {
        activities.push(TripActivity {
            id: row.get(0)?,
            trip_id: row.get(1)?,
            date: row.get(2)?,
            title: row.get(3)?,
            description: row.get(4)?,
            created_by: row.get(5)?,
            sort_order: row.get(6)?,
            created_at: row.get(7)?,
        });
    }

    Ok(Json(activities))
}

pub async fn create_activity(
    State(state): State<AppState>,
    Path(trip_id): Path<String>,
    Json(body): Json<CreateActivityBody>,
) -> Result<(StatusCode, Json<TripActivity>), AppError> {
    // Check membership
    let mut member_rows = state
        .conn
        .query(
            "SELECT user_id FROM trip_members WHERE trip_id = ?1 AND user_id = ?2",
            libsql::params![trip_id.clone(), body.created_by.clone()],
        )
        .await?;

    if member_rows.next().await?.is_none() {
        return Err(AppError::NotFound(format!(
            "User {} is not a member of trip {}",
            body.created_by, trip_id
        )));
    }

    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    let sort_order = body.sort_order.unwrap_or(0);

    state
        .conn
        .execute(
            "INSERT INTO trip_activities (id, trip_id, date, title, description, created_by, sort_order, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            libsql::params![
                id.clone(),
                trip_id.clone(),
                body.date.clone(),
                body.title.clone(),
                body.description.clone(),
                body.created_by.clone(),
                sort_order,
                now.clone()
            ],
        )
        .await?;

    let activity = TripActivity {
        id,
        trip_id,
        date: body.date,
        title: body.title,
        description: body.description,
        created_by: body.created_by,
        sort_order,
        created_at: now,
    };

    Ok((StatusCode::CREATED, Json(activity)))
}

pub async fn update_activity(
    State(state): State<AppState>,
    Path((trip_id, act_id)): Path<(String, String)>,
    Json(body): Json<UpdateActivityBody>,
) -> Result<Json<TripActivity>, AppError> {
    // Fetch existing
    let mut rows = state
        .conn
        .query(
            "SELECT id, trip_id, date, title, description, created_by, sort_order, created_at
             FROM trip_activities WHERE id = ?1 AND trip_id = ?2",
            libsql::params![act_id.clone(), trip_id.clone()],
        )
        .await?;

    let existing = match rows.next().await? {
        Some(row) => TripActivity {
            id: row.get(0)?,
            trip_id: row.get(1)?,
            date: row.get(2)?,
            title: row.get(3)?,
            description: row.get(4)?,
            created_by: row.get(5)?,
            sort_order: row.get(6)?,
            created_at: row.get(7)?,
        },
        None => {
            return Err(AppError::NotFound(format!(
                "Activity {} not found in trip {}",
                act_id, trip_id
            )))
        }
    };

    let new_title = body.title.unwrap_or(existing.title.clone());
    let new_description = body.description.or(existing.description.clone());
    let new_sort_order = body.sort_order.unwrap_or(existing.sort_order);

    state
        .conn
        .execute(
            "UPDATE trip_activities SET title = ?1, description = ?2, sort_order = ?3 WHERE id = ?4",
            libsql::params![
                new_title.clone(),
                new_description.clone(),
                new_sort_order,
                act_id.clone()
            ],
        )
        .await?;

    Ok(Json(TripActivity {
        id: existing.id,
        trip_id: existing.trip_id,
        date: existing.date,
        title: new_title,
        description: new_description,
        created_by: existing.created_by,
        sort_order: new_sort_order,
        created_at: existing.created_at,
    }))
}

pub async fn delete_activity(
    State(state): State<AppState>,
    Path((trip_id, act_id)): Path<(String, String)>,
) -> Result<Json<DeleteResponse>, AppError> {
    let affected = state
        .conn
        .execute(
            "DELETE FROM trip_activities WHERE id = ?1 AND trip_id = ?2",
            libsql::params![act_id, trip_id],
        )
        .await?;

    if affected == 0 {
        return Err(AppError::NotFound("Activity not found".to_string()));
    }

    Ok(Json(DeleteResponse { deleted: true }))
}
