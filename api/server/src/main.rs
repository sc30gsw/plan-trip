//! Serves the plan-trip API. `PLAN_TRIP_ADDR` sets the listen address (default 127.0.0.1:8080).

use std::sync::Arc;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let addr = std::env::var("PLAN_TRIP_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("plan-trip API on http://{addr} (OpenAPI at /openapi.json)");
    let state = plan_trip_server::AppState::new(Arc::new(jiff::Timestamp::now));
    axum::serve(listener, plan_trip_server::app(state)).await
}
