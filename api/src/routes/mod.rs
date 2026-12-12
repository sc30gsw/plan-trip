pub mod activities;
pub mod members;
pub mod trips;

use axum::{
    routing::{delete, get, post, put},
    Router,
};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        // Trips
        .route("/trips", get(trips::list_trips).post(trips::create_trip))
        .route("/trips/:id", get(trips::get_trip))
        // Activities
        .route(
            "/trips/:trip_id/activities",
            get(activities::list_activities).post(activities::create_activity),
        )
        .route(
            "/trips/:trip_id/activities/:act_id",
            put(activities::update_activity).delete(activities::delete_activity),
        )
        // Members
        .route("/trips/:trip_id/members", post(members::add_member))
}
