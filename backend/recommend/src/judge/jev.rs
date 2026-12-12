//! TypeSafe AI の Jev（判断専用モデル）を使う判定器。
//!
//! ⚠ ワイヤーフォーマットは公式ドキュメント (docs.typesafe.ai) で未確認。
//! 分かっているのは「POST {base}/v1/systemone に model / state / questions を送り、
//! question の type は小文字 (choice / score / ...)」まで。
//! レスポンスの形は `JevResponse` に仮置きしているので、公式リファレンスを確認して
//! このファイルの `wire` モジュールだけ直せば済むようにしてある。

use std::{collections::HashMap, time::Duration};

use async_trait::async_trait;

use super::{Judge, JudgeError};
use crate::domain::{Judgment, Preferences, Spot};

#[derive(Debug, Clone)]
pub struct JevConfig {
    pub api_key: String,
    pub base_url: String,
    pub model: String,
    pub timeout: Duration,
}

impl JevConfig {
    /// `JEV_API_KEY` が無ければ None（= Jev を使わない）。
    pub fn from_env() -> Option<Self> {
        let api_key = std::env::var("JEV_API_KEY")
            .ok()
            .filter(|k| !k.is_empty())?;
        Some(Self {
            api_key,
            base_url: std::env::var("JEV_BASE_URL")
                .unwrap_or_else(|_| "https://api.typesafe.ai".into()),
            model: std::env::var("JEV_MODEL").unwrap_or_else(|_| "jev-latest".into()),
            timeout: Duration::from_secs(10),
        })
    }
}

pub struct JevJudge {
    config: JevConfig,
    http: reqwest::Client,
}

impl JevJudge {
    pub fn new(config: JevConfig) -> Result<Self, JudgeError> {
        let http = reqwest::Client::builder().timeout(config.timeout).build()?;
        Ok(Self { config, http })
    }
}

#[async_trait]
impl Judge for JevJudge {
    fn name(&self) -> &'static str {
        "jev"
    }

    async fn judge(
        &self,
        prefs: &Preferences,
        candidates: &[Spot],
    ) -> Result<Vec<Judgment>, JudgeError> {
        if candidates.is_empty() {
            return Ok(Vec::new());
        }
        let body = wire::build_request(&self.config.model, prefs, candidates);
        let resp: wire::JevResponse = self
            .http
            .post(format!("{}/v1/systemone", self.config.base_url))
            .bearer_auth(&self.config.api_key)
            .json(&body)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;
        wire::into_judgments(resp, candidates)
    }
}

mod wire {
    use super::*;
    use serde::{Deserialize, Serialize};

    #[derive(Debug, Serialize)]
    pub struct JevRequest<'a> {
        pub model: &'a str,
        pub state: serde_json::Value,
        pub questions: HashMap<String, Question>,
    }

    #[derive(Debug, Serialize)]
    pub struct Question {
        #[serde(rename = "type")]
        pub kind: &'static str,
        pub question: String,
    }

    /// 仮置き: { "answers": { "<question名>": { "score": 0.8, "confidence": 0.9 } } }
    #[derive(Debug, Deserialize)]
    pub struct JevResponse {
        pub answers: HashMap<String, Answer>,
    }

    #[derive(Debug, Deserialize)]
    pub struct Answer {
        pub score: f32,
        pub confidence: f32,
    }

    pub fn build_request<'a>(
        model: &'a str,
        prefs: &Preferences,
        candidates: &[Spot],
    ) -> JevRequest<'a> {
        let state = serde_json::json!({
            "traveler": {
                "area": prefs.area,
                "interests": prefs.interests,
                "max_price_level": prefs.budget,
            },
            "spots": candidates,
        });
        let questions = candidates
            .iter()
            .map(|s| {
                (
                    s.id.to_string(),
                    Question {
                        kind: "score",
                        question: format!(
                            "この旅行者にとって spot {} ({}) はどれくらい訪れる価値があるか",
                            s.id, s.name
                        ),
                    },
                )
            })
            .collect();
        JevRequest {
            model,
            state,
            questions,
        }
    }

    pub fn into_judgments(
        resp: JevResponse,
        candidates: &[Spot],
    ) -> Result<Vec<Judgment>, JudgeError> {
        candidates
            .iter()
            .map(|s| {
                let a = resp.answers.get(&s.id.to_string()).ok_or_else(|| {
                    JudgeError::InvalidResponse(format!("missing answer for spot {}", s.id))
                })?;
                let in_range = |v: f32| (0.0..=1.0).contains(&v);
                if !in_range(a.score) || !in_range(a.confidence) {
                    return Err(JudgeError::InvalidResponse(format!(
                        "out of range answer for spot {}",
                        s.id
                    )));
                }
                Ok(Judgment {
                    spot_id: s.id,
                    score: a.score,
                    confidence: a.confidence,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn spot(n: u128) -> Spot {
        Spot {
            id: Uuid::from_u128(n),
            name: format!("spot{n}"),
            area: "京都".into(),
            category: "temple".into(),
            tags: vec![],
            description: String::new(),
            price_level: 1,
        }
    }

    fn prefs() -> Preferences {
        Preferences {
            area: "京都".into(),
            interests: vec!["temple".into()],
            budget: Some(2),
            limit: None,
        }
    }

    #[test]
    fn request_has_one_lowercase_score_question_per_spot() {
        let spots = [spot(1), spot(2)];
        let req = wire::build_request("jev-latest", &prefs(), &spots);
        let v = serde_json::to_value(&req).unwrap();
        let qs = v["questions"].as_object().unwrap();
        assert_eq!(qs.len(), 2);
        for q in qs.values() {
            assert_eq!(q["type"], "score");
        }
        assert_eq!(v["state"]["traveler"]["max_price_level"], 2);
    }

    #[test]
    fn rejects_missing_or_out_of_range_answers() {
        let spots = [spot(1)];
        let missing: wire::JevResponse =
            serde_json::from_value(serde_json::json!({"answers": {}})).unwrap();
        assert!(wire::into_judgments(missing, &spots).is_err());

        let bad: wire::JevResponse = serde_json::from_value(serde_json::json!({
            "answers": { spots[0].id.to_string(): {"score": 1.5, "confidence": 0.9} }
        }))
        .unwrap();
        assert!(wire::into_judgments(bad, &spots).is_err());

        let ok: wire::JevResponse = serde_json::from_value(serde_json::json!({
            "answers": { spots[0].id.to_string(): {"score": 0.7, "confidence": 0.9} }
        }))
        .unwrap();
        let j = wire::into_judgments(ok, &spots).unwrap();
        assert_eq!(j[0].score, 0.7);
    }
}
