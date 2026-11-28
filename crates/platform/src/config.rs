use std::{env, net::SocketAddr, path::PathBuf};

use anyhow::Context;

/// Dealbot reads its configuration only from `DEALBOT_*` environment variables
/// (list: docs/operations.md#configuration).
#[derive(Debug, Clone)]
pub struct Config {
    pub listen: SocketAddr,
    pub database_path: PathBuf,
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let listen = var_or("DEALBOT_LISTEN", "127.0.0.1:3002");
        Ok(Self {
            listen: listen
                .parse()
                .with_context(|| format!("DEALBOT_LISTEN is '{listen}', expected host:port"))?,
            database_path: var_or("DEALBOT_DATABASE_PATH", "data/dealbot.sqlite").into(),
        })
    }
}

fn var_or(name: &str, default: &str) -> String {
    env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| default.to_owned())
}
