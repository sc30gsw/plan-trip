use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Trip {
    pub id: String,
    pub name: String,
    pub owner_id: String,
    pub start_date: String,
    pub end_date: String,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TripActivity {
    pub id: String,
    pub trip_id: String,
    pub date: String,
    pub title: String,
    pub description: Option<String>,
    pub created_by: String,
    pub sort_order: i64,
    pub created_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct TripMember {
    pub trip_id: String,
    pub user_id: String,
    pub role: String,
    pub joined_at: String,
}
