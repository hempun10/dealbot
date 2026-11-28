//! Dealbot domain rules. This crate does not depend on Axum, SQLx or any HTTP client,
//! so every rule here is a plain function with plain tests.

pub mod clock;
pub mod command;
pub mod guard;
pub mod item;
pub mod money;
pub mod policy;
