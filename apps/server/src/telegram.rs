//! Telegram: the webhook route and a small Bot API client. Calls go through the Sprites gateway
//! (Custom API connector, `/bot{token}` path template), so the bot token never reaches this process.

use std::time::Duration;

use anyhow::bail;
use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use dealbot_platform::TelegramConfig;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;

use crate::AppState;

#[derive(Clone)]
pub struct Telegram {
    http: reqwest::Client,
    base: String,
    webhook_secret: String,
}

impl Telegram {
    pub fn new(config: &TelegramConfig) -> anyhow::Result<Self> {
        Ok(Self {
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(15))
                .build()?,
            base: config.base.clone(),
            webhook_secret: config.webhook_secret.clone(),
        })
    }

    pub async fn send_message(&self, chat_id: i64, text: &str) -> anyhow::Result<()> {
        let response: ApiResponse = self
            .http
            .post(format!("{}/sendMessage", self.base))
            .json(&SendMessage { chat_id, text })
            .send()
            .await?
            .json()
            .await?;
        if !response.ok {
            bail!(
                "sendMessage failed: {}",
                response.description.unwrap_or_default()
            );
        }
        Ok(())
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
}

#[derive(Debug, Deserialize)]
pub struct Chat {
    pub id: i64,
}

#[derive(Debug, Deserialize)]
pub struct User {
    pub id: i64,
}

#[derive(Serialize)]
struct SendMessage<'a> {
    chat_id: i64,
    text: &'a str,
}

#[derive(Deserialize)]
struct ApiResponse {
    ok: bool,
    description: Option<String>,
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

/// Step 1: echo the text and tell the sender their Telegram id, which the seller needs for
/// `DEALBOT_SELLER_TELEGRAM_ID`.
async fn handle(state: &AppState, telegram: &Telegram, update: Update) -> anyhow::Result<()> {
    let Some(message) = update.message else {
        return Ok(());
    };
    let Some(text) = message.text else {
        return Ok(());
    };
    let from = message.from.map(|user| user.id);
    let role = match (from, state.seller_telegram_id) {
        (Some(id), Some(seller)) if id == seller => "seller",
        (_, Some(_)) => "buyer",
        (_, None) => "unknown (DEALBOT_SELLER_TELEGRAM_ID is not set)",
    };
    tracing::info!(chat = message.chat.id, from = ?from, role, "Telegram message");
    let id = from.map_or_else(|| "unknown".to_owned(), |id| id.to_string());
    let reply = format!("echo: {text}\n\nyour Telegram id: {id}\nrole: {role}");
    telegram.send_message(message.chat.id, &reply).await
}

/// Compares in time independent of where the first difference is.
fn same_secret(given: &[u8], expected: &[u8]) -> bool {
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
