//! The seller's chat with the bot: list a phone from a photo + description, and commands
//! (post, discard, list, sold, release, price).

use dealbot::{
    command::{self, Command},
    item::{Actor, ItemStatus},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::SqlitePool;

use crate::{
    AppState,
    telegram::{Message, Telegram},
};

const HELP: &str = "Send a phone to list: a photo with a caption like \"iPhone 13, 128GB, 89% battery, small scratch, 52k, lowest 48k\".\n\nCommands: post · discard · list · sold P001 · release P001 · price P001 50k · tick";

const LISTING_INSTRUCTIONS: &str = "You turn a phone seller's short note into a shop listing.
Extract only what the note says. Use null or [] for anything it does not state; never guess.
price: the asking price in rupees as an integer (52k = 52000, 1.2 lakh = 120000).
floor_price: the lowest price the seller will accept if the note gives one (lowest, last, min, final), else null.
caption: a short post for buyers, 2 to 4 lines, in the seller's own voice and language mix (examples below).
It states the asking price, the key specs and any defects honestly, using only facts the note gives: never add a condition
(clean, like new, mint), accessories, warranty or any other claim the note does not state. It never mentions the lowest price or room to bargain.
No hashtags and no emojis; the shop adds the item code itself.";

#[derive(Debug, Deserialize)]
struct Listing {
    model: String,
    brand: Option<String>,
    storage: Option<String>,
    ram: Option<String>,
    battery_health: Option<String>,
    condition: Option<String>,
    defects: Vec<String>,
    price: i64,
    floor_price: Option<i64>,
    accessories: Vec<String>,
    caption: String,
}

/// `latin_only`: the seller wrote in Latin letters, so the caption buyers see may not contain Devanagari.
fn listing_schema(latin_only: bool) -> Value {
    let caption = if latin_only {
        json!({ "type": "string", "pattern": format!("^[^{}-{}]*$", '\u{0900}', '\u{097F}') })
    } else {
        json!({ "type": "string" })
    };
    let text = json!({ "type": ["string", "null"] });
    let list = json!({ "type": "array", "items": { "type": "string" } });
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["model", "brand", "storage", "ram", "battery_health", "condition", "defects",
                     "price", "floor_price", "accessories", "caption"],
        "properties": {
            "model": { "type": "string", "description": "e.g. iPhone 13 Pro" },
            "brand": text, "storage": text, "ram": text,
            "battery_health": { "type": ["string", "null"], "description": "e.g. 89%" },
            "condition": text,
            "defects": list, "accessories": list,
            "price": { "type": "integer" },
            "floor_price": { "type": ["integer", "null"] },
            "caption": caption,
        },
    })
}

pub async fn handle(
    state: &AppState,
    telegram: &Telegram,
    message: &Message,
) -> anyhow::Result<()> {
    let chat = message.chat.id;
    let photo = message.photo.last().map(|size| size.file_id.as_str());
    let Some(text) = message.text.as_deref().or(message.caption.as_deref()) else {
        // ponytail: album photos after the first (no caption) are ignored; group them by media_group_id if sellers send albums.
        if photo.is_some() && message.media_group_id.is_none() {
            telegram
                .send_message(
                    chat,
                    "Send the photo with the phone's details as its caption.",
                )
                .await?;
        }
        return Ok(());
    };
    if let Some(replied) = &message.reply_to_message
        && crate::buyer::relay_seller_answer(state, telegram, replied.message_id, text).await?
    {
        telegram.send_message(chat, "Sent ✅").await?;
        return Ok(());
    }
    let db = &state.db;
    let reply = match command::parse(text) {
        Command::Listing => return create_listing(state, telegram, chat, text, photo).await,
        Command::Post => post(state, telegram).await?,
        Command::Discard => match sqlx::query("DELETE FROM items WHERE status = 'draft'")
            .execute(db)
            .await?
            .rows_affected()
        {
            0 => "There is no draft.".to_owned(),
            _ => "Draft discarded.".to_owned(),
        },
        Command::List => list(db).await?,
        Command::Tick => {
            let done = crate::tick::run(state, telegram).await?;
            format!(
                "Tick done: {} hold prompt(s), {} message(s) sent, {} skipped.",
                done.holds_prompted, done.sent, done.skipped
            )
        }
        Command::Sold(code) => match transition(db, &code, ItemStatus::Sold).await? {
            Ok(item_id) => match crate::buyer::item_sold(state, telegram, item_id).await? {
                0 => format!("#{code} marked sold ✅"),
                told => format!(
                    "#{code} marked sold ✅ {told} waiting buyer(s) get a soft sorry and the waitlist offer (after quiet hours if it is late)."
                ),
            },
            Err(problem) => problem,
        },
        Command::Release(code) => match transition(db, &code, ItemStatus::Available).await? {
            Ok(item_id) => match crate::buyer::item_released(state, telegram, item_id).await? {
                Some(name) => format!(
                    "#{code} is available again. {name} is first in line and gets a message (after quiet hours if it is late)."
                ),
                None => format!("#{code} is available again."),
            },
            Err(problem) => problem,
        },
        Command::Price(code, amount) => price(db, &code, amount).await?,
        Command::Help => HELP.to_owned(),
    };
    telegram.send_message(chat, &reply).await.map(drop)
}

async fn create_listing(
    state: &AppState,
    telegram: &Telegram,
    chat: i64,
    text: &str,
    photo: Option<&str>,
) -> anyhow::Result<()> {
    let Some(writer) = &state.writer else {
        return telegram
            .send_message(
                chat,
                "The writer model is not configured (DEALBOT_OPENAI_BASE).",
            )
            .await
            .map(drop);
    };
    telegram.typing(chat).await.ok();
    let tone: Option<String> = sqlx::query_scalar("SELECT tone_examples FROM shop WHERE id = 1")
        .fetch_optional(&state.db)
        .await?;
    let tone: Vec<String> = tone
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default();
    let instructions = format!(
        "{LISTING_INSTRUCTIONS}\n\nThe seller's past replies to buyers:\n{}",
        tone.iter()
            .map(|t| format!("- {}", dealbot::guard::strip_emoji(t)))
            .collect::<Vec<_>>()
            .join("\n")
    );
    // One retry that names the problem (a caption with the lowest price, a price the seller didn't write).
    let mut input = text.to_owned();
    let mut attempt = 0;
    let listing = loop {
        attempt += 1;
        let mut listing: Listing = writer
            .json(
                &instructions,
                &input,
                "listing",
                listing_schema(!dealbot::guard::devanagari(text)),
            )
            .await?;
        listing.caption = dealbot::guard::strip_emoji(&listing.caption);
        match command::check_listing(text, listing.price, listing.floor_price, &listing.caption) {
            Ok(()) => break listing,
            Err(problem) if attempt < 2 => {
                tracing::warn!(%problem, "listing rejected; retrying");
                input = format!(
                    "{text}\n\n(Your previous answer was rejected because {problem}. Answer again without that.)"
                );
            }
            Err(problem) => {
                let reply = format!(
                    "Sorry, {problem}. Send the description again, e.g. \"iPhone 13, 128GB, 89% battery, 52k, lowest 48k\"."
                );
                return telegram.send_message(chat, &reply).await.map(drop);
            }
        }
    };

    // One draft at a time: a new description replaces the unposted one.
    let mut tx = state.db.begin().await?;
    sqlx::query("DELETE FROM items WHERE status = 'draft'")
        .execute(&mut *tx)
        .await?;
    let code: String = sqlx::query_scalar(
        "INSERT INTO items (code, model, brand, storage, battery, condition, defects, price, floor_price, photos, caption, extra_facts)
         VALUES ((SELECT printf('P%03d', COALESCE(MAX(id), 0) + 1) FROM items), ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
         RETURNING code",
    )
    .bind(&listing.model)
    .bind(&listing.brand)
    .bind(&listing.storage)
    .bind(&listing.battery_health)
    .bind(&listing.condition)
    .bind(serde_json::to_string(&listing.defects)?)
    .bind(listing.price)
    .bind(listing.floor_price)
    .bind(serde_json::to_string(&photo.into_iter().collect::<Vec<_>>())?)
    .bind(&listing.caption)
    .bind(json!({ "ram": listing.ram, "accessories": listing.accessories }).to_string())
    .fetch_one(&mut *tx)
    .await?;
    tx.commit().await?;

    let specs = [
        Some(listing.model.clone()),
        listing.storage.clone(),
        listing.ram.clone(),
        listing
            .battery_health
            .as_ref()
            .map(|b| format!("battery {b}")),
        listing.condition.clone(),
    ];
    let mut preview = format!(
        "#{code} draft\n\n{}\n\n{}\nPrice: Rs {}",
        listing.caption,
        specs.into_iter().flatten().collect::<Vec<_>>().join(" · "),
        listing.price
    );
    if let Some(floor) = listing.floor_price {
        preview += &format!(" · lowest Rs {floor} (never shown to buyers)");
    }
    if !listing.defects.is_empty() {
        preview += &format!("\nDefects: {}", listing.defects.join(", "));
    }
    preview += "\n\nReply \"post\" to publish, or send a corrected description.";
    match photo {
        Some(file_id) => telegram.send_photo(chat, file_id, &preview).await,
        None => telegram.send_message(chat, &preview).await.map(drop),
    }
}

/// Publishes the draft, then checks the waitlist for buyers who want a phone like it.
async fn post(state: &AppState, telegram: &Telegram) -> anyhow::Result<String> {
    let db = &state.db;
    let draft: Option<(String, String)> =
        sqlx::query_as("SELECT code, COALESCE(caption, '') FROM items WHERE status = 'draft'")
            .fetch_optional(db)
            .await?;
    let Some((code, caption)) = draft else {
        return Ok("There is no draft. Send a phone to list first.".to_owned());
    };
    let item_id = match transition(db, &code, ItemStatus::Available).await? {
        Ok(item_id) => item_id,
        Err(problem) => return Ok(problem),
    };
    let mut reply = format!(
        "#{code} is live ✅ Buyers can ask about it now.\n\nCaption for your posts:\n#{code} {caption}"
    );
    match crate::waitlist::match_new_item(state, telegram, item_id).await {
        Ok(Some(summary)) => reply += &format!("\n\n{summary}"),
        Ok(None) => {}
        Err(error) => {
            tracing::error!(error = %format!("{error:#}"), item_id, "waitlist matching failed");
            reply += "\n\nI couldn't check the waitlist this time.";
        }
    }
    Ok(reply)
}

async fn list(db: &SqlitePool) -> anyhow::Result<String> {
    let rows: Vec<(String, String, Option<String>, i64, String)> = sqlx::query_as(
        "SELECT code, model, storage, price, status FROM items ORDER BY status = 'sold', id DESC LIMIT 20",
    )
    .fetch_all(db)
    .await?;
    if rows.is_empty() {
        return Ok("No items yet.".to_owned());
    }
    Ok(rows
        .into_iter()
        .map(|(code, model, storage, price, status)| {
            format!(
                "#{code} {model} {} · Rs {price} · {status}",
                storage.unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n"))
}

async fn price(db: &SqlitePool, code: &str, amount: i64) -> anyhow::Result<String> {
    let changed = sqlx::query(
        "UPDATE items SET price = ? WHERE code = ? AND status <> 'sold' AND (floor_price IS NULL OR floor_price <= ?)",
    )
    .bind(amount)
    .bind(code)
    .bind(amount)
    .execute(db)
    .await?
    .rows_affected();
    Ok(match changed {
        0 => format!(
            "Couldn't change #{code}: it doesn't exist, it's sold, or Rs {amount} is below its lowest price."
        ),
        _ => format!("#{code} now costs Rs {amount}. Update the price in your posts too."),
    })
}

/// Seller-driven status change; returns the item id. The outer error is a database failure; the inner one is a
/// message for the seller (unknown code, move not allowed, someone changed it first).
async fn transition(
    db: &SqlitePool,
    code: &str,
    to: ItemStatus,
) -> anyhow::Result<Result<i64, String>> {
    let row: Option<(i64, String)> = sqlx::query_as("SELECT id, status FROM items WHERE code = ?")
        .bind(code)
        .fetch_optional(db)
        .await?;
    let Some((id, status)) = row else {
        return Ok(Err(format!(
            "There is no #{code}. Send \"list\" to see your items."
        )));
    };
    let from = ItemStatus::parse(&status).unwrap_or(ItemStatus::Sold);
    if !from.can_move_to(to, Actor::Seller) {
        return Ok(Err(format!(
            "#{code} is {status}, so it can't become {}.",
            to.as_str()
        )));
    }
    let sql = match to {
        ItemStatus::Sold => "UPDATE items SET status = 'sold', sold_at = unixepoch() WHERE id = ? AND status = ?",
        _ => "UPDATE items SET status = 'available', reserved_by = NULL, hold_until = NULL, hold_prompted_at = NULL,
              reservation = NULL WHERE id = ? AND status = ?",
    };
    let changed = sqlx::query(sql)
        .bind(id)
        .bind(&status)
        .execute(db)
        .await?
        .rows_affected();
    Ok(match changed {
        0 => Err(format!(
            "#{code} changed just now. Send \"list\" and try again."
        )),
        _ => Ok(id),
    })
}
