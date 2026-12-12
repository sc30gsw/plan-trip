use std::collections::HashMap;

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

/// 同じカテゴリを 1 件選ぶごとに、そのカテゴリの次の候補から引く値。
/// 一致率が 1 段階 (興味 4 つ中 1 つ) 違う程度の差なら、別カテゴリを優先する。
pub const SAME_CATEGORY_PENALTY: f32 = 0.25;

/// 候補にスコアを付け、上位 limit 件をおすすめ順に返す。
///
/// 単純なスコア順だと同じカテゴリ（寺ばかり等）に偏るので、貪欲法で 1 件ずつ選び、
/// 既に選んだのと同じカテゴリには `SAME_CATEGORY_PENALTY × 選んだ件数` を引いて比べる。
/// 返す `score` は減点前の値。同点は名前順。
pub fn rank(prefs: &Preferences, candidates: Vec<Spot>) -> Vec<Recommendation> {
    let mut pool: Vec<Recommendation> = candidates
        .into_iter()
        .map(|spot| Recommendation {
            score: score(prefs, &spot),
            spot,
        })
        .collect();
    pool.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.spot.name.cmp(&b.spot.name))
    });

    let limit = prefs.limit().min(pool.len());
    let mut picked: Vec<Recommendation> = Vec::with_capacity(limit);
    let mut picked_per_category: HashMap<String, usize> = HashMap::new();
    while picked.len() < limit {
        let adjusted = |r: &Recommendation| {
            let n = picked_per_category
                .get(&r.spot.category)
                .copied()
                .unwrap_or(0);
            r.score - SAME_CATEGORY_PENALTY * n as f32
        };
        // pool はスコア→名前順なので、最初に見つかった最大値を取れば同点は名前順になる
        let best = (0..pool.len())
            .reduce(|best, i| {
                if adjusted(&pool[i]) > adjusted(&pool[best]) {
                    i
                } else {
                    best
                }
            })
            .expect("pool is non-empty while picked < limit");
        let rec = pool.remove(best);
        *picked_per_category
            .entry(rec.spot.category.clone())
            .or_default() += 1;
        picked.push(rec);
    }
    picked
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
            exclude_spot_ids: vec![],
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

    fn ranked_names(interests: &[&str], limit: usize, spots: Vec<Spot>) -> Vec<String> {
        rank(&prefs(interests, Some(limit)), spots)
            .into_iter()
            .map(|r| r.spot.name)
            .collect()
    }

    #[test]
    fn spreads_categories_when_scores_are_close() {
        // 興味なし = 全部 0.5。カテゴリが交互になる
        let spots = vec![
            spot("a", "temple", &[]),
            spot("b", "temple", &[]),
            spot("c", "temple", &[]),
            spot("d", "food", &[]),
            spot("e", "nature", &[]),
        ];
        assert_eq!(ranked_names(&[], 4, spots), ["a", "d", "e", "b"]);
    }

    #[test]
    fn strong_match_still_beats_diversity() {
        // temple は 1.0、food は 0.0。1.0 - 0.25 > 0.0 なので寺が続く
        let spots = vec![
            spot("a", "temple", &[]),
            spot("b", "temple", &[]),
            spot("z", "food", &[]),
        ];
        assert_eq!(ranked_names(&["temple"], 2, spots), ["a", "b"]);
    }

    #[test]
    fn returns_raw_score_not_penalized_one() {
        let spots = vec![spot("a", "temple", &[]), spot("b", "temple", &[])];
        let recs = rank(&prefs(&["temple"], None), spots);
        assert!(recs.iter().all(|r| r.score == 1.0));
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
