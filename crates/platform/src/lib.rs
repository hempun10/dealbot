//! Infrastructure shared by the server: configuration from `DEALBOT_*` variables and SQLite.

pub mod config;
pub mod database;

pub use config::{Config, TelegramConfig};

/// Migrations in `crates/platform/migrations`, embedded in the binary and run at startup.
pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");
