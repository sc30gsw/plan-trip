use plan_trip_server::http;
use plan_trip_store::Store;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = std::env::var("PLAN_TRIP_DB").unwrap_or_else(|_| "plan-trip.db".to_owned());
    let addr = std::env::var("PLAN_TRIP_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_owned());
    let store = Store::open(&db).await?;
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    println!("listening on http://{}", listener.local_addr()?);
    axum::serve(listener, http::router(store)).await?;
    Ok(())
}
