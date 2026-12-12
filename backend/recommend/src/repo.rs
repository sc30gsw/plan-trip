use sqlx::PgPool;

use uuid::Uuid;

use crate::domain::{AreaSummary, Spot, TagSummary};

/// エリアと予算で候補スポットを絞り込む。`exclude` の ID は候補に入れない。
///
/// 返すのは、カテゴリごとに「一致した興味の数が多い順→名前順」で上位 `limit` 件だけ。
/// `ranking::rank` では同じカテゴリのスポットはどれも同じだけ減点されるので、
/// 1 つのカテゴリからはこの順に最大 `limit` 件しか選ばれない。そのため全件を並べたのと同じ結果になる（B-105）。
/// 名前は `COLLATE "C"`（バイト順）で比べ、Rust の `String::cmp` と揃える。
pub async fn find_candidates(
    pool: &PgPool,
    area: &str,
    budget: Option<i16>,
    exclude: &[Uuid],
    interests: &[String],
    limit: usize,
) -> sqlx::Result<Vec<Spot>> {
    sqlx::query_as::<_, Spot>(
        r#"
        SELECT id, name, area, category, tags, description, price_level
        FROM (
            SELECT s.*,
                   ROW_NUMBER() OVER (
                       PARTITION BY s.category
                       ORDER BY (
                           SELECT count(*) FROM unnest($4::TEXT[]) AS i
                           WHERE i = s.category OR i = ANY(s.tags)
                       ) DESC, s.name COLLATE "C", s.id
                   ) AS rn
            FROM spots s
            WHERE s.area = $1
              AND ($2::SMALLINT IS NULL OR s.price_level <= $2)
              AND s.id <> ALL($3)
        ) ranked
        WHERE rn <= $5
        ORDER BY name COLLATE "C", id
        "#,
    )
    .bind(area)
    .bind(budget)
    .bind(exclude)
    .bind(interests)
    .bind(i64::try_from(limit).unwrap_or(i64::MAX))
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
