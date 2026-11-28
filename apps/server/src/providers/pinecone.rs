//! Pinecone waitlist index (integrated embedding, `multilingual-e5-large`, text field `wants_text`).
//! The connector reaches the index's data plane at `<base>/indexes/<name>/…`.

use std::time::Duration;

use anyhow::{Context, bail};
use serde::Deserialize;
use serde_json::{Value, json};

pub const INDEX: &str = "dealbot-waitlist";
pub const NAMESPACE: &str = "waitlist";
const API_VERSION: &str = "2025-04";

#[derive(Clone)]
pub struct Pinecone {
    http: reqwest::Client,
    base: String,
}

#[derive(Debug, Deserialize)]
pub struct Hit {
    #[serde(rename = "_id")]
    pub id: String,
    #[serde(rename = "_score")]
    pub score: f64,
}

impl Pinecone {
    pub fn new(base: &str) -> anyhow::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .build()?,
            base: base.to_owned(),
        })
    }

    async fn post(&self, path: &str, content_type: &str, body: String) -> anyhow::Result<String> {
        let response = self
            .http
            .post(format!(
                "{}/indexes/{INDEX}/records/namespaces/{NAMESPACE}/{path}",
                self.base
            ))
            .header("X-Pinecone-API-Version", API_VERSION)
            .header("Content-Type", content_type)
            .body(body)
            .send()
            .await?;
        let status = response.status();
        let text = response.text().await?;
        if !status.is_success() {
            bail!(
                "Pinecone {path} answered {status}: {}",
                text.chars().take(300).collect::<String>()
            );
        }
        Ok(text)
    }

    /// Insert or replace one record (`_id`, `wants_text` and metadata fields).
    pub async fn upsert(&self, record: &Value) -> anyhow::Result<()> {
        self.post("upsert", "application/x-ndjson", format!("{record}\n"))
            .await
            .map(drop)
    }

    pub async fn search(&self, text: &str, top_k: u32, filter: Value) -> anyhow::Result<Vec<Hit>> {
        let body = json!({ "query": { "inputs": { "text": text }, "top_k": top_k, "filter": filter }, "fields": ["wants_text"] });
        let text = self
            .post("search", "application/json", body.to_string())
            .await?;
        let mut response: Value =
            serde_json::from_str(&text).context("unexpected Pinecone response")?;
        Ok(serde_json::from_value(response["result"]["hits"].take()).unwrap_or_default())
    }
}
