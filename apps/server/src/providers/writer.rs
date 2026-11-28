//! The writer model: OpenAI `gpt-5.4-mini` through the OpenAI connector, Responses API with strict
//! JSON Schema output. It writes text and extracts fields; it never decides what to do.

use std::time::Duration;

use anyhow::{Context, bail};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// gpt-5.4-mini: better romanized Nepali than gpt-4.1-mini, which was barely faster per turn (see .ai/lessons.md).
pub const MODEL: &str = "gpt-5.4-mini";

#[derive(Clone)]
pub struct Writer {
    http: reqwest::Client,
    base: String,
}

#[derive(Deserialize)]
struct Response {
    status: String,
    #[serde(default)]
    output: Vec<OutputItem>,
    incomplete_details: Option<Value>,
}

#[derive(Deserialize)]
struct OutputItem {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    content: Vec<Content>,
}

#[derive(Deserialize)]
struct Content {
    #[serde(rename = "type")]
    kind: String,
    text: Option<String>,
    refusal: Option<String>,
}

impl Writer {
    pub fn new(base: &str) -> anyhow::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(30))
                .build()?,
            base: base.to_owned(),
        })
    }

    /// One request whose output must match `schema` (strict mode: every property required,
    /// `additionalProperties: false`, optional fields as `["string", "null"]`).
    pub async fn json<T: DeserializeOwned>(
        &self,
        instructions: &str,
        input: &str,
        name: &str,
        schema: Value,
    ) -> anyhow::Result<T> {
        let mut body = json!({
            "model": MODEL,
            "instructions": instructions,
            "input": input,
            "text": { "format": { "type": "json_schema", "name": name, "strict": true, "schema": schema } },
        });
        // Only reasoning models accept this (gpt-4.1 answers 400).
        if MODEL.starts_with("gpt-5") {
            body["reasoning"] = json!({ "effort": "low" });
        }
        let response = self
            .http
            .post(format!("{}/v1/responses", self.base))
            .json(&body)
            .send()
            .await?;
        let status = response.status();
        let text = response.text().await?;
        if !status.is_success() {
            bail!(
                "OpenAI answered {status}: {}",
                text.chars().take(300).collect::<String>()
            );
        }
        let response: Response =
            serde_json::from_str(&text).context("unexpected OpenAI response")?;
        if response.status != "completed" {
            bail!(
                "OpenAI response {}: {:?}",
                response.status,
                response.incomplete_details
            );
        }
        let content = response
            .output
            .iter()
            .filter(|item| item.kind == "message")
            .flat_map(|item| &item.content)
            .next()
            .context("OpenAI response has no message")?;
        if let Some(refusal) = &content.refusal {
            bail!("OpenAI refused: {refusal}");
        }
        match (content.kind.as_str(), &content.text) {
            ("output_text", Some(text)) => {
                serde_json::from_str(text).context("OpenAI output does not match the schema")
            }
            _ => bail!("OpenAI message has no text"),
        }
    }
}
