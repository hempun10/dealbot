use std::{env, net::SocketAddr, path::PathBuf};

use anyhow::{Context, bail};

/// Dealbot reads its configuration only from `DEALBOT_*` environment variables
/// (list: docs/operations.md#configuration). The binary also loads `.env` from its working
/// directory first (on the Sprite: `~/dealbot/.env`, not in git).
#[derive(Debug, Clone)]
pub struct Config {
    pub listen: SocketAddr,
    pub database_path: PathBuf,
    pub telegram: Option<TelegramConfig>,
    pub seller_telegram_id: Option<i64>,
    /// Gateway URL of the OpenAI connector (writer model).
    pub openai_base: Option<String>,
    /// Gateway URL of the TypeSafe connector (Jev).
    pub typesafe_base: Option<String>,
    /// Gateway URL of the Pinecone connector (the index is reached at `<base>/indexes/dealbot-waitlist`).
    pub pinecone_base: Option<String>,
    /// Bearer token for `POST /tick` (16+ characters); without it the route answers 404.
    pub tick_token: Option<String>,
    /// Token for the dashboard API (`/api/*`); without it those routes answer 404.
    pub dashboard_token: Option<String>,
}

/// The Telegram connector's gateway URL and the secret Telegram sends with every webhook call.
#[derive(Debug, Clone)]
pub struct TelegramConfig {
    pub base: String,
    pub webhook_secret: String,
    /// Gateway URL of a second Custom API connector with base URL `https://api.telegram.org/file` (photo downloads for
    /// the dashboard). Optional: without it the dashboard shows no photos.
    pub file_base: Option<String>,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let listen = var("DEALBOT_LISTEN").unwrap_or_else(|| "127.0.0.1:3002".into());
        let telegram = match (
            var("DEALBOT_TELEGRAM_BASE"),
            var("DEALBOT_TELEGRAM_WEBHOOK_SECRET"),
        ) {
            (None, None) => None,
            (Some(base), Some(webhook_secret)) if valid_secret(&webhook_secret) => {
                Some(TelegramConfig {
                    base: base.trim_end_matches('/').to_owned(),
                    webhook_secret,
                    file_base: var("DEALBOT_TELEGRAM_FILE_BASE")
                        .map(|base| base.trim_end_matches('/').to_owned()),
                })
            }
            _ => bail!(
                "set both DEALBOT_TELEGRAM_BASE and DEALBOT_TELEGRAM_WEBHOOK_SECRET \
                 (16 to 256 characters: letters, digits, _ and -)"
            ),
        };
        let seller_telegram_id = var("DEALBOT_SELLER_TELEGRAM_ID")
            .map(|id| {
                id.parse().with_context(|| {
                    format!("DEALBOT_SELLER_TELEGRAM_ID is '{id}', expected a number")
                })
            })
            .transpose()?;
        Ok(Self {
            listen: listen
                .parse()
                .with_context(|| format!("DEALBOT_LISTEN is '{listen}', expected host:port"))?,
            database_path: var("DEALBOT_DATABASE_PATH")
                .unwrap_or_else(|| "data/dealbot.sqlite".into())
                .into(),
            telegram,
            seller_telegram_id,
            openai_base: var("DEALBOT_OPENAI_BASE")
                .map(|base| base.trim_end_matches('/').to_owned()),
            typesafe_base: var("DEALBOT_TYPESAFE_BASE")
                .map(|base| base.trim_end_matches('/').to_owned()),
            pinecone_base: var("DEALBOT_PINECONE_BASE")
                .map(|base| base.trim_end_matches('/').to_owned()),
            tick_token: token("DEALBOT_TICK_TOKEN")?,
            dashboard_token: token("DEALBOT_DASHBOARD_TOKEN")?,
        })
    }
}

/// Telegram accepts 1 to 256 characters of A-Z, a-z, 0-9, _ and -; we require at least 16.
fn valid_secret(secret: &str) -> bool {
    (16..=256).contains(&secret.len())
        && secret
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

fn token(name: &str) -> anyhow::Result<Option<String>> {
    match var(name) {
        Some(token) if !valid_secret(&token) => {
            bail!("{name} must be 16 to 256 characters: letters, digits, _ and -")
        }
        token => Ok(token),
    }
}

fn var(name: &str) -> Option<String> {
    env::var(name).ok().filter(|v| !v.is_empty())
}

#[cfg(test)]
mod tests {
    use super::valid_secret;

    #[test]
    fn webhook_secret_rules() {
        assert!(valid_secret(&"a1_-".repeat(4)));
        assert!(!valid_secret("short"));
        assert!(!valid_secret(&"x".repeat(257)));
        assert!(!valid_secret("has space in it, sixteen+"));
    }
}
