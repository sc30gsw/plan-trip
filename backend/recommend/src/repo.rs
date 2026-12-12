use sqlx::PgPool;

use crate::domain::Spot;

/// 判定器に渡す候補の上限（Jev 呼び出しのコストを抑える）。
pub const MAX_CANDIDATES: i64 = 50;

/// エリアと予算で候補スポットを絞り込む。
pub async fn find_candidates(
    pool: &PgPool,
    area: &str,
    budget: Option<i16>,
) -> sqlx::Result<Vec<Spot>> {
    sqlx::query_as::<_, Spot>(
        r#"
        SELECT id, name, area, category, tags, description, price_level
        FROM spots
        WHERE area = $1
          AND ($2::SMALLINT IS NULL OR price_level <= $2)
        ORDER BY name
        LIMIT $3
        "#,
    )
    .bind(area)
    .bind(budget)
    .bind(MAX_CANDIDATES)
    .fetch_all(pool)
    .await
}
