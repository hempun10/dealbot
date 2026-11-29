//! Telegram: the webhook route and a small Bot API client. Calls go through the Sprites gateway
//! (Custom API connector, `/bot{token}` path template), so the bot token never reaches this process.

use std::time::Duration;

use anyhow::{Context, bail};
use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use dealbot_platform::TelegramConfig;
use serde::Deserialize;
use serde_json::json;
use sqlx::SqlitePool;

use crate::AppState;

#[derive(Clone)]
pub struct Telegram {
    http: reqwest::Client,
    base: String,
    file_base: Option<String>,
    webhook_secret: String,
}

impl Telegram {
    pub fn new(config: &TelegramConfig) -> anyhow::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .build()?,
            base: config.base.clone(),
            file_base: config.file_base.clone(),
            webhook_secret: config.webhook_secret.clone(),
        })
    }

    /// Returns the sent message's id (seller alerts keep it to match the seller's reply).
    pub async fn send_message(&self, chat_id: i64, text: &str) -> anyhow::Result<i64> {
        let message = self
            .call("sendMessage", json!({ "chat_id": chat_id, "text": text }))
            .await?;
        message["message_id"]
            .as_i64()
            .context("sendMessage returned no message_id")
    }

    /// `caption` is cut to Telegram's 1024-character limit.
    pub async fn send_photo(
        &self,
        chat_id: i64,
        file_id: &str,
        caption: &str,
    ) -> anyhow::Result<()> {
        let caption: String = caption.chars().take(1024).collect();
        self.call(
            "sendPhoto",
            json!({ "chat_id": chat_id, "photo": file_id, "caption": caption }),
        )
        .await?;
        Ok(())
    }

    /// Downloads a photo by file id (`getFile`, then the file connector). None: no file connector configured.
    pub async fn download(&self, file_id: &str) -> anyhow::Result<Option<Bytes>> {
        let Some(file_base) = &self.file_base else {
            return Ok(None);
        };
        let file = self.call("getFile", json!({ "file_id": file_id })).await?;
        let path = file["file_path"]
            .as_str()
            .context("getFile returned no file_path")?;
        let response = self
            .http
            .get(format!("{file_base}/{path}"))
            .send()
            .await?
            .error_for_status()?;
        Ok(Some(response.bytes().await?))
    }

    /// "typing…" in the chat while the writer model works.
    pub async fn typing(&self, chat_id: i64) -> anyhow::Result<()> {
        self.call(
            "sendChatAction",
            json!({ "chat_id": chat_id, "action": "typing" }),
        )
        .await?;
        Ok(())
    }

    async fn call(
        &self,
        method: &str,
        body: serde_json::Value,
    ) -> anyhow::Result<serde_json::Value> {
        let response: ApiResponse = self
            .http
            .post(format!("{}/{method}", self.base))
            .json(&body)
            .send()
            .await?
            .json()
            .await?;
        if !response.ok {
            bail!(
                "{method} failed: {}",
                response.description.unwrap_or_default()
            );
        }
        Ok(response.result.unwrap_or_default())
    }
}

/// The parts of a Telegram update we read. Unknown fields are ignored.
#[derive(Debug, Deserialize)]
pub struct Update {
    pub update_id: i64,
    pub message: Option<Message>,
}

#[derive(Debug, Deserialize)]
pub struct Message {
    pub chat: Chat,
    pub from: Option<User>,
    pub text: Option<String>,
    pub caption: Option<String>,
    /// Sizes of one photo, smallest first.
    #[serde(default)]
    pub photo: Vec<PhotoSize>,
    pub media_group_id: Option<String>,
    pub reply_to_message: Option<Box<Replied>>,
}

#[derive(Debug, Deserialize)]
pub struct Replied {
    pub message_id: i64,
}

#[derive(Debug, Deserialize)]
pub struct PhotoSize {
    pub file_id: String,
}

#[derive(Debug, Deserialize)]
pub struct Chat {
    pub id: i64,
    /// "private", "group", "supergroup" or "channel".
    #[serde(rename = "type", default)]
    pub kind: String,
}

#[derive(Debug, Deserialize)]
pub struct User {
    pub id: i64,
    pub first_name: Option<String>,
}

#[derive(Deserialize)]
struct ApiResponse {
    ok: bool,
    description: Option<String>,
    result: Option<serde_json::Value>,
}

/// `POST /webhook/telegram`: check the secret, deduplicate, handle, then answer 200.
/// A Sprite can pause once the request ends, so all work happens before the response.
pub async fn webhook(State(state): State<AppState>, headers: HeaderMap, body: Bytes) -> StatusCode {
    let Some(telegram) = &state.telegram else {
        return StatusCode::NOT_FOUND;
    };
    let given = headers
        .get("x-telegram-bot-api-secret-token")
        .map(|v| v.as_bytes())
        .unwrap_or_default();
    if !same_secret(given, telegram.webhook_secret.as_bytes()) {
        return StatusCode::UNAUTHORIZED;
    }
    let update: Update = match serde_json::from_slice(&body) {
        Ok(update) => update,
        Err(error) => {
            // 200: a retry would send the same unreadable body again.
            tracing::warn!(%error, "unreadable Telegram update");
            return StatusCode::OK;
        }
    };
    match first_time(&state.db, update.update_id).await {
        Ok(true) => {}
        Ok(false) => return StatusCode::OK,
        Err(error) => {
            tracing::error!(%error, update_id = update.update_id, "could not record the update");
            return StatusCode::INTERNAL_SERVER_ERROR;
        }
    }
    if let Err(error) = handle(&state, telegram, update).await {
        tracing::error!(error = %format!("{error:#}"), "Telegram update failed");
    }
    // Scheduled work rides along with traffic (the Sprite is awake now anyway).
    if let Err(error) = crate::tick::run(&state, telegram).await {
        tracing::error!(error = %format!("{error:#}"), "tick after update failed");
    }
    StatusCode::OK
}

/// True the first time an update id is seen. Telegram retries, and retries can arrive out of order.
async fn first_time(db: &SqlitePool, update_id: i64) -> sqlx::Result<bool> {
    let result =
        sqlx::query("INSERT INTO processed_updates (update_id) VALUES (?) ON CONFLICT DO NOTHING")
            .bind(update_id)
            .execute(db)
            .await?;
    Ok(result.rows_affected() == 1)
}

/// The seller's messages go to the seller flow, everyone else's to the buyer pipeline.
async fn handle(state: &AppState, telegram: &Telegram, update: Update) -> anyhow::Result<()> {
    let Some(message) = update.message else {
        return Ok(());
    };
    // Buyers and the seller talk to the bot one to one; ignore groups it was added to.
    if message.chat.kind != "private" {
        tracing::info!(chat = message.chat.id, kind = %message.chat.kind, "ignoring a non-private chat");
        return Ok(());
    }
    let from = message.from.as_ref().map(|user| user.id);
    let is_seller = from.is_some() && from == state.seller_telegram_id;
    tracing::info!(chat = message.chat.id, from = ?from, is_seller, "Telegram message");
    if is_seller {
        crate::seller::handle(state, telegram, &message).await
    } else {
        crate::buyer::handle(state, telegram, &message).await
    }
}

/// Compares in time independent of where the first difference is.
pub(crate) fn same_secret(given: &[u8], expected: &[u8]) -> bool {
    given.len() == expected.len()
        && given
            .iter()
            .zip(expected)
            .fold(0u8, |acc, (a, b)| acc | (a ^ b))
            == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_comparison() {
        assert!(same_secret(b"abc123", b"abc123"));
        assert!(!same_secret(b"abc124", b"abc123"));
        assert!(!same_secret(b"abc", b"abc123"));
        assert!(!same_secret(b"", b"abc123"));
    }

    #[test]
    fn reads_a_text_update_and_ignores_unknown_fields() {
        let update: Update = serde_json::from_str(
            r#"{"update_id": 7, "message": {"message_id": 1, "date": 0, "chat": {"id": 42, "type": "private"},
                "from": {"id": 42, "is_bot": false, "first_name": "Sita"}, "text": "available?"}}"#,
        )
        .unwrap();
        let message = update.message.unwrap();
        assert_eq!((update.update_id, message.chat.id), (7, 42));
        assert_eq!(message.from.unwrap().id, 42);
        assert_eq!(message.text.as_deref(), Some("available?"));
    }

    #[test]
    fn reads_an_update_without_a_message() {
        let update: Update =
            serde_json::from_str(r#"{"update_id": 8, "edited_message": {}}"#).unwrap();
        assert!(update.message.is_none());
    }
}
