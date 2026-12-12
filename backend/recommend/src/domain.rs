//! レコメンドのデータの形。ここが他メンバー（計画側・画面側）との契約になる。

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

/// 観光スポット。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct Spot {
    pub id: Uuid,
    pub name: String,
    pub area: String,
    pub category: String,
    pub tags: Vec<String>,
    pub description: String,
    /// 1 (安い) 〜 4 (高い)
    pub price_level: i16,
}

/// 旅行者の希望。`POST /api/recommendations` のリクエストボディ。
/// 知らないフィールドは 400 にする（綴り間違いで除外が黙って効かないのを防ぐ。B-104）。
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub struct Preferences {
    #[schema(example = "京都")]
    pub area: String,
    /// 興味タグ。spot の category か tags に一致すると加点。
    #[serde(default)]
    #[schema(example = json!(["temple", "photo"]))]
    pub interests: Vec<String>,
    /// 許容する最大の price_level (1〜4)。省略時は制限なし。
    #[schema(minimum = 1, maximum = 4)]
    pub budget: Option<i16>,
    /// 返す件数 (1〜20)。省略時は 5。
    #[schema(minimum = 1, maximum = 20)]
    pub limit: Option<usize>,
    /// おすすめから外すスポット ID（旅程に入っているスポットなど）。最大 100 件。
    #[serde(default)]
    pub exclude_spot_ids: Vec<Uuid>,
}

pub const DEFAULT_LIMIT: usize = 5;
pub const MAX_LIMIT: usize = 20;
/// `exclude_spot_ids` と `GET /api/spots?ids=` で受け付ける ID の最大数。
pub const MAX_IDS: usize = 100;

impl Preferences {
    pub fn validate(&self) -> Result<(), String> {
        if self.area.trim().is_empty() {
            return Err("area must not be empty".into());
        }
        if let Some(b) = self.budget
            && !(1..=4).contains(&b)
        {
            return Err("budget must be between 1 and 4".into());
        }
        if let Some(l) = self.limit
            && !(1..=MAX_LIMIT).contains(&l)
        {
            return Err(format!("limit must be between 1 and {MAX_LIMIT}"));
        }
        if self.exclude_spot_ids.len() > MAX_IDS {
            return Err(format!("exclude_spot_ids must have at most {MAX_IDS} ids"));
        }
        Ok(())
    }

    pub fn limit(&self) -> usize {
        self.limit.unwrap_or(DEFAULT_LIMIT)
    }
}

/// レスポンスの 1 件。
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct Recommendation {
    pub spot: Spot,
    /// おすすめ度 0.0〜1.0（興味タグとの一致率）
    pub score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RecommendationsResponse {
    pub recommendations: Vec<Recommendation>,
}

/// エリアと、そこに登録されているスポット数。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct AreaSummary {
    pub name: String,
    pub spot_count: i64,
}

/// 興味タグ（category と tags の和集合）と、そのタグを持つスポット数。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::FromRow, ToSchema)]
pub struct TagSummary {
    pub tag: String,
    pub spot_count: i64,
}

/// エラー時のレスポンス。
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ErrorBody {
    pub error: String,
}

/// `GET /api/spots?ids=` のレスポンス。
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct SpotsResponse {
    /// 見つかったスポット。リクエストの ids の順（重複は 1 件にまとめる）。
    pub spots: Vec<Spot>,
    /// 見つからなかった ID（削除されたスポットなど）。
    pub missing_ids: Vec<Uuid>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prefs_excluding(n: usize) -> Preferences {
        Preferences {
            area: "京都".into(),
            interests: vec![],
            budget: None,
            limit: None,
            exclude_spot_ids: (0..n as u128).map(Uuid::from_u128).collect(),
        }
    }

    #[test]
    fn exclude_spot_ids_accepts_up_to_max_ids() {
        assert!(prefs_excluding(MAX_IDS).validate().is_ok());
        assert!(prefs_excluding(MAX_IDS + 1).validate().is_err());
    }
}
