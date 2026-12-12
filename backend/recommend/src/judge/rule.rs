use async_trait::async_trait;

use super::{Judge, JudgeError};
use crate::domain::{Judgment, Preferences, Spot};

/// 興味タグとの一致率でスコアを付ける、決定的なルールベース判定器。
#[derive(Debug, Default, Clone, Copy)]
pub struct RuleJudge;

impl RuleJudge {
    pub fn score(prefs: &Preferences, spot: &Spot) -> f32 {
        if prefs.interests.is_empty() {
            return 0.5;
        }
        let hits = prefs
            .interests
            .iter()
            .filter(|i| spot.category == **i || spot.tags.contains(i))
            .count();
        hits as f32 / prefs.interests.len() as f32
    }
}

#[async_trait]
impl Judge for RuleJudge {
    fn name(&self) -> &'static str {
        "rule"
    }

    async fn judge(
        &self,
        prefs: &Preferences,
        candidates: &[Spot],
    ) -> Result<Vec<Judgment>, JudgeError> {
        Ok(candidates
            .iter()
            .map(|s| Judgment {
                spot_id: s.id,
                score: Self::score(prefs, s),
                confidence: 1.0,
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn spot(category: &str, tags: &[&str]) -> Spot {
        Spot {
            id: Uuid::nil(),
            name: "x".into(),
            area: "京都".into(),
            category: category.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            description: String::new(),
            price_level: 1,
        }
    }

    fn prefs(interests: &[&str]) -> Preferences {
        Preferences {
            area: "京都".into(),
            interests: interests.iter().map(|t| t.to_string()).collect(),
            budget: None,
            limit: None,
        }
    }

    #[test]
    fn counts_category_and_tag_matches() {
        let s = spot("temple", &["history", "photo"]);
        assert_eq!(RuleJudge::score(&prefs(&["temple", "photo"]), &s), 1.0);
        assert_eq!(RuleJudge::score(&prefs(&["temple", "food"]), &s), 0.5);
        assert_eq!(RuleJudge::score(&prefs(&["food"]), &s), 0.0);
    }

    #[test]
    fn neutral_without_interests() {
        assert_eq!(RuleJudge::score(&prefs(&[]), &spot("food", &[])), 0.5);
    }
}
