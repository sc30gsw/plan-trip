use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;

use crate::{
    error::AppError,
    models::TripMember,
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct AddMemberBody {
    pub user_id: String,
    pub role: String,
}

pub async fn add_member(
    State(state): State<AppState>,
    Path(trip_id): Path<String>,
    Json(body): Json<AddMemberBody>,
) -> Result<(StatusCode, Json<TripMember>), AppError> {
    let now = chrono::Utc::now().to_rfc3339();

    state
        .conn
        .execute(
            "INSERT INTO trip_members (trip_id, user_id, role, joined_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(trip_id, user_id) DO UPDATE SET role = excluded.role",
            libsql::params![
                trip_id.clone(),
                body.user_id.clone(),
                body.role.clone(),
                now.clone()
            ],
        )
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(TripMember {
            trip_id,
            user_id: body.user_id,
            role: body.role,
            joined_at: now,
        }),
    ))
}
