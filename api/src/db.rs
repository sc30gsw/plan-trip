use libsql::{Builder, Connection};

pub async fn connect() -> anyhow::Result<Connection> {
    let url = std::env::var("TURSO_DB_URL")?;
    let token = std::env::var("TURSO_AUTH_TOKEN").unwrap_or_default();
    let db = Builder::new_remote(url, token).build().await?;
    Ok(db.connect()?)
}

pub async fn migrate(conn: &Connection) -> anyhow::Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS trips (
            id         TEXT PRIMARY KEY,
            name       TEXT NOT NULL,
            owner_id   TEXT NOT NULL,
            start_date TEXT NOT NULL,
            end_date   TEXT NOT NULL,
            created_at TEXT NOT NULL
        )",
        libsql::params![],
    )
    .await?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS trip_activities (
            id          TEXT PRIMARY KEY,
            trip_id     TEXT NOT NULL,
            date        TEXT NOT NULL,
            title       TEXT NOT NULL,
            description TEXT,
            created_by  TEXT NOT NULL,
            sort_order  INTEGER NOT NULL DEFAULT 0,
            created_at  TEXT NOT NULL,
            FOREIGN KEY (trip_id) REFERENCES trips(id)
        )",
        libsql::params![],
    )
    .await?;

    conn.execute(
        "CREATE TABLE IF NOT EXISTS trip_members (
            trip_id   TEXT NOT NULL,
            user_id   TEXT NOT NULL,
            role      TEXT NOT NULL CHECK(role IN ('owner', 'editor')),
            joined_at TEXT NOT NULL,
            PRIMARY KEY (trip_id, user_id),
            FOREIGN KEY (trip_id) REFERENCES trips(id)
        )",
        libsql::params![],
    )
    .await?;

    Ok(())
}
