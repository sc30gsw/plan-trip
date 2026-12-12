use std::collections::HashMap;

use crate::domain::{Judgment, Recommendation, Spot};

/// 判断結果を候補に結合し、score → confidence → 名前 の順で並べて上位 limit 件を返す。
/// 判断が付かなかった候補は除外する。
pub fn rank(
    candidates: Vec<Spot>,
    judgments: &[Judgment],
    judged_by: &str,
    limit: usize,
) -> Vec<Recommendation> {
    let by_id: HashMap<_, _> = judgments.iter().map(|j| (j.spot_id, j)).collect();
    let mut recs: Vec<Recommendation> = candidates
        .into_iter()
        .filter_map(|spot| {
            let j = by_id.get(&spot.id)?;
            Some(Recommendation {
                score: j.score,
                confidence: j.confidence,
                judged_by: judged_by.to_string(),
                spot,
            })
        })
        .collect();
    recs.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then(b.confidence.total_cmp(&a.confidence))
            .then_with(|| a.spot.name.cmp(&b.spot.name))
    });
    recs.truncate(limit);
    recs
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn spot(n: u128, name: &str) -> Spot {
        Spot {
            id: Uuid::from_u128(n),
            name: name.into(),
            area: "京都".into(),
            category: "temple".into(),
            tags: vec![],
            description: String::new(),
            price_level: 1,
        }
    }

    fn j(n: u128, score: f32, confidence: f32) -> Judgment {
        Judgment {
            spot_id: Uuid::from_u128(n),
            score,
            confidence,
        }
    }

    #[test]
    fn orders_by_score_then_confidence_then_name_and_truncates() {
        let spots = vec![spot(1, "c"), spot(2, "b"), spot(3, "a"), spot(4, "d")];
        let js = [
            j(1, 0.9, 0.5),
            j(2, 0.9, 0.8),
            j(3, 0.9, 0.8),
            j(4, 0.1, 1.0),
        ];
        let names: Vec<_> = rank(spots, &js, "rule", 3)
            .into_iter()
            .map(|r| r.spot.name)
            .collect();
        assert_eq!(names, ["a", "b", "c"]);
    }

    #[test]
    fn drops_candidates_without_judgment() {
        let recs = rank(
            vec![spot(1, "a"), spot(2, "b")],
            &[j(2, 0.3, 1.0)],
            "jev",
            5,
        );
        assert_eq!(recs.len(), 1);
        assert_eq!(recs[0].spot.name, "b");
        assert_eq!(recs[0].judged_by, "jev");
    }
}
