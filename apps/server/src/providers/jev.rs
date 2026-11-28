//! Jev (TypeSafe AI, `POST /v1/systemone`): Choice, Score and Noul answers about a buyer, all
//! questions in one request. It cannot extract numbers or text.

use std::time::Duration;

use anyhow::{Context, bail};
use serde_json::{Value, json};

pub const MODEL: &str = "jev-latest";

#[derive(Clone)]
pub struct Jev {
    http: reqwest::Client,
    base: String,
}

impl Jev {
    pub fn new(base: &str) -> anyhow::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .build()?,
            base: base.to_owned(),
        })
    }

    /// Returns the `answers` object: `{ name: { choice | score | noul, confidence, probabilities } }`.
    pub async fn ask(&self, state: &Value, questions: &Value) -> anyhow::Result<Value> {
        let response = self
            .http
            .post(format!("{}/v1/systemone", self.base))
            .json(&json!({ "model": MODEL, "state": state, "questions": questions }))
            .send()
            .await?;
        let status = response.status();
        let text = response.text().await?;
        if !status.is_success() {
            bail!(
                "Jev answered {status}: {}",
                text.chars().take(300).collect::<String>()
            );
        }
        let mut body: Value = serde_json::from_str(&text).context("unexpected Jev response")?;
        Ok(body["answers"].take())
    }
}
