use crate::domain::{Preferences, Recommendation, Spot};

/// 興味タグとの一致率。spot の category か tags に一致した興味の割合 (0.0〜1.0)。
/// 興味が空なら全スポット 0.5（中立）。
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

/// 候補にスコアを付け、score 降順 → 名前順で並べて上位 limit 件を返す。
pub fn rank(prefs: &Preferences, candidates: Vec<Spot>) -> Vec<Recommendation> {
    let mut recs: Vec<Recommendation> = candidates
        .into_iter()
        .map(|spot| Recommendation {
            score: score(prefs, &spot),
            spot,
        })
        .collect();
    recs.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.spot.name.cmp(&b.spot.name))
    });
    recs.truncate(prefs.limit());
    recs
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn spot(name: &str, category: &str, tags: &[&str]) -> Spot {
        Spot {
            id: Uuid::new_v4(),
            name: name.into(),
            area: "京都".into(),
            category: category.into(),
            tags: tags.iter().map(|t| t.to_string()).collect(),
            description: String::new(),
            price_level: 1,
        }
    }

    fn prefs(interests: &[&str], limit: Option<usize>) -> Preferences {
        Preferences {
            area: "京都".into(),
            interests: interests.iter().map(|t| t.to_string()).collect(),
            budget: None,
            limit,
        }
    }

    #[test]
    fn counts_category_and_tag_matches() {
        let s = spot("x", "temple", &["history", "photo"]);
        assert_eq!(score(&prefs(&["temple", "photo"], None), &s), 1.0);
        assert_eq!(score(&prefs(&["temple", "food"], None), &s), 0.5);
        assert_eq!(score(&prefs(&["food"], None), &s), 0.0);
    }

    #[test]
    fn neutral_without_interests() {
        assert_eq!(score(&prefs(&[], None), &spot("x", "food", &[])), 0.5);
    }

    #[test]
    fn orders_by_score_then_name_and_truncates() {
        let spots = vec![
            spot("c", "temple", &[]),
            spot("b", "food", &[]),
            spot("a", "temple", &[]),
        ];
        let names: Vec<_> = rank(&prefs(&["temple"], Some(2)), spots)
            .into_iter()
            .map(|r| r.spot.name)
            .collect();
        assert_eq!(names, ["a", "c"]);
    }
}
