use sqlx::PgPool;

use uuid::Uuid;

use crate::domain::{AreaSummary, Spot, TagSummary};

/// 1 リクエストで扱う候補の上限。
pub const MAX_CANDIDATES: i64 = 50;

/// エリアと予算で候補スポットを絞り込む。`exclude` の ID は候補に入れない。
pub async fn find_candidates(
    pool: &PgPool,
    area: &str,
    budget: Option<i16>,
    exclude: &[Uuid],
) -> sqlx::Result<Vec<Spot>> {
    sqlx::query_as::<_, Spot>(
        r#"
        SELECT id, name, area, category, tags, description, price_level
        FROM spots
        WHERE area = $1
          AND ($2::SMALLINT IS NULL OR price_level <= $2)
          AND id <> ALL($4)
        ORDER BY name
        LIMIT $3
        "#,
    )
    .bind(area)
    .bind(budget)
    .bind(MAX_CANDIDATES)
    .bind(exclude)
    .fetch_all(pool)
    .await
}

/// スポットが 1 件以上あるエリアを、件数の多い順に返す。
pub async fn list_areas(pool: &PgPool) -> sqlx::Result<Vec<AreaSummary>> {
    sqlx::query_as::<_, AreaSummary>(
        r#"
        SELECT area AS name, COUNT(*) AS spot_count
        FROM spots
        GROUP BY area
        ORDER BY spot_count DESC, name
        "#,
    )
    .fetch_all(pool)
    .await
}

/// 興味タグとして選べる値（category と tags の和集合）を、件数の多い順に返す。
/// 1 スポットで category と tag が同じ値でも 1 件と数える。
pub async fn list_tags(pool: &PgPool, area: Option<&str>) -> sqlx::Result<Vec<TagSummary>> {
    sqlx::query_as::<_, TagSummary>(
        r#"
        SELECT t.tag, COUNT(DISTINCT s.id) AS spot_count
        FROM spots s
        CROSS JOIN LATERAL unnest(array_append(s.tags, s.category)) AS t(tag)
        WHERE ($1::TEXT IS NULL OR s.area = $1)
        GROUP BY t.tag
        ORDER BY spot_count DESC, t.tag
        "#,
    )
    .bind(area)
    .fetch_all(pool)
    .await
}

pub async fn find_spot(pool: &PgPool, id: Uuid) -> sqlx::Result<Option<Spot>> {
    sqlx::query_as::<_, Spot>(
        "SELECT id, name, area, category, tags, description, price_level FROM spots WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

/// ID のスポットをまとめて取得する。順番は保証しない。
pub async fn find_spots(pool: &PgPool, ids: &[Uuid]) -> sqlx::Result<Vec<Spot>> {
    sqlx::query_as::<_, Spot>(
        "SELECT id, name, area, category, tags, description, price_level FROM spots WHERE id = ANY($1)",
    )
    .bind(ids)
    .fetch_all(pool)
    .await
}
