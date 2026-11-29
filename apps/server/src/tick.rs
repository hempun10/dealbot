//! Scheduled work. A Sprite has no reliable timers, so this runs on `POST /tick`, on the seller's
//! "tick" command and at the end of every webhook. Every row is claimed before it is acted on,
//! so overlapping runs never send twice.

use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
};
use serde::Serialize;
use serde_json::{Value, json};

use crate::{AppState, buyer, telegram::Telegram};

#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct Summary {
    pub holds_prompted: u32,
    pub sent: u32,
    pub skipped: u32,
}

pub async fn route(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Summary>, StatusCode> {
    let (Some(token), Some(telegram)) = (&state.tick_token, &state.telegram) else {
        return Err(StatusCode::NOT_FOUND);
    };
    if !crate::telegram::same_secret(
        bearer(&headers).unwrap_or_default().as_bytes(),
        token.as_bytes(),
    ) {
        return Err(StatusCode::UNAUTHORIZED);
    }
    run(&state, telegram).await.map(Json).map_err(|error| {
        tracing::error!(error = %format!("{error:#}"), "tick failed");
        StatusCode::INTERNAL_SERVER_ERROR
    })
}

pub(crate) fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
}

/// Runs scheduled work, then tells open dashboards to reload (every webhook ends here too).
pub async fn run(state: &AppState, telegram: &Telegram) -> anyhow::Result<Summary> {
    let summary = run_due(state, telegram).await;
    // No receiver (no open dashboard) is not an error.
    let _ = state.events.send(());
    summary
}

async fn run_due(state: &AppState, telegram: &Telegram) -> anyhow::Result<Summary> {
    let db = &state.db;
    let mut summary = Summary::default();

    // 1. Holds that ran out: ask the seller once. Only the seller sells or releases.
    let expired: Vec<(i64, String, Option<String>)> = sqlx::query_as(
        "SELECT i.id, i.code, b.name FROM items i LEFT JOIN buyers b ON b.id = i.reserved_by
         WHERE i.status = 'reserved' AND i.hold_until <= unixepoch() AND i.hold_prompted_at IS NULL",
    )
    .fetch_all(db)
    .await?;
    for (id, code, name) in expired {
        let claimed = sqlx::query("UPDATE items SET hold_prompted_at = unixepoch() WHERE id = ? AND hold_prompted_at IS NULL")
            .bind(id)
            .execute(db)
            .await?
            .rows_affected()
            == 1;
        if let (true, Some(seller)) = (claimed, state.seller_telegram_id) {
            let name = name.unwrap_or_else(|| "the buyer".into());
            let prompt = format!(
                "⏰ The hold on #{code} for {name} has ended. Did they come?\n\nsold {code} · release {code}"
            );
            telegram.send_message(seller, &prompt).await?;
            summary.holds_prompted += 1;
        }
    }

    // 2. Follow-ups and messages that waited for quiet hours to end.
    let due: Vec<(i64, i64, Option<i64>, String)> = sqlx::query_as(
        "SELECT id, buyer_id, item_id, kind FROM followups WHERE status = 'pending' AND due_at <= unixepoch() ORDER BY due_at LIMIT 20",
    )
    .fetch_all(db)
    .await?;
    for (id, buyer_id, item_id, kind) in due {
        let claimed =
            sqlx::query("UPDATE followups SET status = 'sent' WHERE id = ? AND status = 'pending'")
                .bind(id)
                .execute(db)
                .await?
                .rows_affected()
                == 1;
        if !claimed {
            continue;
        }
        let sent = match item_id {
            Some(item_id) => deliver(state, telegram, buyer_id, item_id, &kind).await.unwrap_or_else(|error| {
                tracing::error!(error = %format!("{error:#}"), followup = id, "follow-up failed");
                false
            }),
            None => false,
        };
        if sent {
            summary.sent += 1;
        } else {
            sqlx::query("UPDATE followups SET status = 'cancelled' WHERE id = ?")
                .bind(id)
                .execute(db)
                .await?;
            summary.skipped += 1;
        }
    }
    Ok(summary)
}

/// Sends one due row if it still makes sense. False: skipped (or queued again for quiet hours).
async fn deliver(
    state: &AppState,
    telegram: &Telegram,
    buyer_id: i64,
    item_id: i64,
    kind: &str,
) -> anyhow::Result<bool> {
    let db = &state.db;
    let item = buyer::load_item(db, item_id).await?;
    let available = item.status == "available";
    match kind {
        "follow_up" => {
            let still_open =
                available || (item.status == "reserved" && item.reserved_by == Some(buyer_id));
            if !still_open {
                return Ok(false);
            }
            if let Some(jev) = &state.jev {
                let answers = jev
                    .ask(
                        &json!({ "item": item.public_facts(), "last_messages": buyer::conversation(db, buyer_id).await? }),
                        &json!({ "worth_it": { "type": "noul", "instructions":
                            "The buyer has gone quiet. Would one friendly follow-up about this phone be welcome now, rather than pushy or pointless?" } }),
                    )
                    .await?;
                if answers["worth_it"]["noul"].as_f64().unwrap_or(0.0) < 0.5 {
                    return Ok(false);
                }
            }
            let buyer_type: Option<String> =
                sqlx::query_scalar("SELECT type FROM buyers WHERE id = ?")
                    .bind(buyer_id)
                    .fetch_one(db)
                    .await?;
            buyer::reach_out(
                state,
                telegram,
                buyer_id,
                item_id,
                "follow_up",
                json!({ "buyer_type": buyer_type }),
            )
            .await
        }
        "waitlist_match" if available => {
            let wants: Option<String> =
                sqlx::query_scalar("SELECT wants_text FROM waitlist WHERE buyer_id = ? AND active = 1 ORDER BY id DESC LIMIT 1")
                    .bind(buyer_id)
                    .fetch_optional(db)
                    .await?;
            match wants {
                Some(wants) => {
                    buyer::reach_out(
                        state,
                        telegram,
                        buyer_id,
                        item_id,
                        kind,
                        json!({ "wants": wants }),
                    )
                    .await
                }
                None => Ok(false), // they said stop
            }
        }
        "item_free_again" if available => {
            buyer::reach_out(state, telegram, buyer_id, item_id, kind, Value::Null).await
        }
        "offer_waitlist" => {
            buyer::reach_out(state, telegram, buyer_id, item_id, kind, Value::Null).await
        }
        _ => Ok(false),
    }
}
