use std::sync::Arc;

use super::{Judge, JudgeError, Judged};
use crate::domain::{Preferences, Spot};

/// 本命の判定器が失敗したら予備の判定器で判断する。
#[derive(Clone)]
pub struct FallbackJudge {
    primary: Option<Arc<dyn Judge>>,
    fallback: Arc<dyn Judge>,
}

impl FallbackJudge {
    pub fn new(primary: Option<Arc<dyn Judge>>, fallback: Arc<dyn Judge>) -> Self {
        Self { primary, fallback }
    }

    pub async fn judge(
        &self,
        prefs: &Preferences,
        candidates: &[Spot],
    ) -> Result<Judged, JudgeError> {
        if let Some(primary) = &self.primary {
            match primary.judge(prefs, candidates).await {
                Ok(judgments) => {
                    return Ok(Judged {
                        judged_by: primary.name(),
                        judgments,
                    });
                }
                Err(e) => tracing::warn!(
                    judge = primary.name(),
                    error = %e,
                    "primary judge failed, falling back"
                ),
            }
        }
        Ok(Judged {
            judged_by: self.fallback.name(),
            judgments: self.fallback.judge(prefs, candidates).await?,
        })
    }
}
