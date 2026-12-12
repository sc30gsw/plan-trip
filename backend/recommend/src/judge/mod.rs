//! 判定器。候補スポットそれぞれに「おすすめ度」と「確信度」を付ける。
//!
//! Jev（判断専用 AI）を本命とし、未設定・障害時はルールベースにフォールバックする。

mod fallback;
mod jev;
mod rule;

use async_trait::async_trait;

use crate::domain::{Judgment, Preferences, Spot};

pub use fallback::FallbackJudge;
pub use jev::{JevConfig, JevJudge};
pub use rule::RuleJudge;

#[derive(Debug, thiserror::Error)]
pub enum JudgeError {
    #[error("judge request failed: {0}")]
    Request(#[from] reqwest::Error),
    #[error("judge returned an unexpected response: {0}")]
    InvalidResponse(String),
}

#[async_trait]
pub trait Judge: Send + Sync {
    /// 判定器の名前。レスポンスの `judged_by` に入る。
    fn name(&self) -> &'static str;

    /// 候補ごとに 1 件の Judgment を返す。順番は問わない。
    async fn judge(
        &self,
        prefs: &Preferences,
        candidates: &[Spot],
    ) -> Result<Vec<Judgment>, JudgeError>;
}

/// どの判定器が実際に判断したかを含む結果。
pub struct Judged {
    pub judged_by: &'static str,
    pub judgments: Vec<Judgment>,
}
