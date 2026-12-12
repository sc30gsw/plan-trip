//! レコメンドのデータの形。ここが他メンバー（計画側・画面側）との契約になる。

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// 観光スポット。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, sqlx::FromRow)]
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
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preferences {
    pub area: String,
    #[serde(default)]
    pub interests: Vec<String>,
    /// 許容する最大の price_level (1〜4)。省略時は制限なし。
    pub budget: Option<i16>,
    /// 返す件数 (1〜20)。省略時は 5。
    pub limit: Option<usize>,
}

pub const DEFAULT_LIMIT: usize = 5;
pub const MAX_LIMIT: usize = 20;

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
        Ok(())
    }

    pub fn limit(&self) -> usize {
        self.limit.unwrap_or(DEFAULT_LIMIT)
    }
}

/// 判定器 (Jev またはルール) が 1 スポットに下した判断。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Judgment {
    pub spot_id: Uuid,
    /// おすすめ度 0.0〜1.0
    pub score: f32,
    /// 判断の確信度 0.0〜1.0
    pub confidence: f32,
}

/// レスポンスの 1 件。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub spot: Spot,
    pub score: f32,
    pub confidence: f32,
    /// どの判定器が判断したか ("jev" / "rule")
    pub judged_by: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecommendationsResponse {
    pub recommendations: Vec<Recommendation>,
}
