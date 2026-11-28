//! Waitlist: entries go to Pinecone; a newly posted phone is searched against them (recall) and
//! Jev confirms each candidate (precision) before the buyer hears about it.

use dealbot::policy::{MATCH_BUDGET_SHARE, MATCH_JEV_YES, MATCH_MIN_SCORE};
use serde_json::{Map, Value, json};

use crate::{AppState, buyer, telegram::Telegram};

/// Stored as the budget when the buyer gave none, so the budget filter keeps them.
const NO_BUDGET: i64 = 9_999_999;

/// The buyer said "stop": keep the record but stop matching it.
pub async fn deactivate(
    state: &AppState,
    waitlist_id: i64,
    buyer_id: i64,
    wants: &str,
    budget: Option<i64>,
) -> anyhow::Result<()> {
    let Some(pinecone) = &state.pinecone else {
        return Ok(());
    };
    pinecone
        .upsert(&json!({
            "_id": format!("wl_{waitlist_id}"), "wants_text": wants, "max_budget": budget.unwrap_or(NO_BUDGET),
            "has_budget": budget.is_some(), "active": false, "buyer_id": buyer_id,
        }))
        .await
}

pub async fn index_entry(
    state: &AppState,
    waitlist_id: i64,
    buyer_id: i64,
    wants: &str,
    budget: Option<i64>,
) -> anyhow::Result<()> {
    let Some(pinecone) = &state.pinecone else {
        return Ok(());
    };
    let id = format!("wl_{waitlist_id}");
    pinecone
        .upsert(&json!({
            "_id": id, "wants_text": wants, "max_budget": budget.unwrap_or(NO_BUDGET),
            "has_budget": budget.is_some(), "active": true, "buyer_id": buyer_id,
        }))
        .await?;
    sqlx::query("UPDATE waitlist SET pinecone_id = ? WHERE id = ?")
        .bind(&id)
        .bind(waitlist_id)
        .execute(&state.db)
        .await?;
    Ok(())
}

/// buyer_id, name, wants_text, max_budget, seriousness
type WaitingRow = (i64, Option<String>, String, Option<i64>, Option<f64>);

struct Candidate {
    waitlist_id: i64,
    score: f64,
    buyer_id: i64,
    name: String,
    wants: String,
    budget: Option<i64>,
    seriousness: f64,
}

/// Runs when a phone goes live. Returns a summary for the seller, or None without Pinecone/Jev.
pub async fn match_new_item(
    state: &AppState,
    telegram: &Telegram,
    item_id: i64,
) -> anyhow::Result<Option<String>> {
    let (Some(pinecone), Some(jev)) = (&state.pinecone, &state.jev) else {
        return Ok(None);
    };
    let db = &state.db;
    let item = buyer::load_item(db, item_id).await?;
    let description = [
        Some(item.model.clone()),
        item.storage.clone(),
        item.battery.clone().map(|b| format!("battery {b}")),
        item.condition.clone(),
    ]
    .into_iter()
    .flatten()
    .chain([format!("Rs {}", item.price)])
    .collect::<Vec<_>>()
    .join(", ");
    let min_budget = (item.price as f64 * MATCH_BUDGET_SHARE) as i64;
    let hits = pinecone
        .search(
            &description,
            10,
            json!({ "active": true, "max_budget": { "$gte": min_budget } }),
        )
        .await?;

    let mut candidates = Vec::new();
    for hit in hits.iter().filter(|hit| hit.score >= MATCH_MIN_SCORE) {
        let Some(waitlist_id) = hit
            .id
            .strip_prefix("wl_")
            .and_then(|n| n.parse::<i64>().ok())
        else {
            continue;
        };
        let row: Option<WaitingRow> = sqlx::query_as(
            "SELECT w.buyer_id, b.name, w.wants_text, w.max_budget, b.seriousness FROM waitlist w JOIN buyers b ON b.id = w.buyer_id
             WHERE w.id = ?1 AND w.active = 1 AND NOT EXISTS (SELECT 1 FROM matches m WHERE m.waitlist_id = w.id AND m.item_id = ?2)",
        )
        .bind(waitlist_id)
        .bind(item_id)
        .fetch_optional(db)
        .await?;
        if let Some((buyer_id, name, wants, budget, seriousness)) = row {
            candidates.push(Candidate {
                waitlist_id,
                score: hit.score,
                buyer_id,
                name: name.unwrap_or_else(|| "A buyer".into()),
                wants,
                budget,
                seriousness: seriousness.unwrap_or(0.0),
            });
        }
    }
    if candidates.is_empty() {
        return Ok(Some(
            "Waitlist: nobody waiting for a phone like this yet.".into(),
        ));
    }

    // One Jev request, one Noul question per candidate.
    let key = |c: &Candidate| format!("wl_{}", c.waitlist_id);
    let questions: Map<String, Value> = candidates
        .iter()
        .map(|c| {
            let instructions = format!(
                "Would the buyer of waitlist entry {} likely be interested in this phone? The same model or a better one \
                 (newer, Pro, more storage) within their budget counts as interested; a different brand or a clearly lower \
                 model does not.",
                key(c)
            );
            (
                key(c),
                json!({ "type": "noul", "instructions": instructions }),
            )
        })
        .collect();
    let waiting: Map<String, Value> = candidates
        .iter()
        .map(|c| (key(c), json!({ "wants": c.wants, "budget": c.budget })))
        .collect();
    let answers = jev
        .ask(
            &json!({ "phone": item.public_facts(), "waitlist": waiting }),
            &Value::Object(questions),
        )
        .await?;

    let mut lines = Vec::new();
    let mut confirmed = Vec::new();
    for c in candidates {
        let yes = answers[key(&c)]["noul"].as_f64().unwrap_or(0.0);
        sqlx::query("INSERT INTO matches (waitlist_id, item_id, score, jev_yes) VALUES (?, ?, ?, ?) ON CONFLICT DO NOTHING")
            .bind(c.waitlist_id)
            .bind(item_id)
            .bind(c.score)
            .bind(yes)
            .execute(db)
            .await?;
        let ok = yes >= MATCH_JEV_YES;
        lines.push(format!(
            "{} {}: “{}” · similarity {:.2} · Jev yes {:.2}",
            if ok { "✅" } else { "✗" },
            c.name,
            c.wants,
            c.score,
            yes
        ));
        if ok {
            confirmed.push(c);
        }
    }
    // Most serious buyers hear first.
    confirmed.sort_by(|a, b| b.seriousness.total_cmp(&a.seriousness));
    for c in &confirmed {
        if let Err(error) = buyer::reach_out(
            state,
            telegram,
            c.buyer_id,
            item_id,
            "waitlist_match",
            json!({ "wants": c.wants }),
        )
        .await
        {
            tracing::error!(error = %format!("{error:#}"), buyer_id = c.buyer_id, "could not tell a waitlist match");
            continue;
        }
        sqlx::query(
            "UPDATE matches SET notified_at = unixepoch() WHERE waitlist_id = ? AND item_id = ?",
        )
        .bind(c.waitlist_id)
        .bind(item_id)
        .execute(db)
        .await?;
    }
    Ok(Some(format!(
        "Waitlist matches for #{} ({} told, after quiet hours if it is late):\n{}",
        item.code,
        confirmed.len(),
        lines.join("\n")
    )))
}
