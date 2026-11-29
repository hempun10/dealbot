//! The seller's dashboard: the web app (apps/web, embedded at build time) and its API.
//! Every `/api` route needs `Authorization: Bearer <DEALBOT_DASHBOARD_TOKEN>`. The page itself holds no data.

use std::{collections::HashMap, convert::Infallible};

use axum::{
    Json, Router,
    extract::{Path, Request, State},
    http::{StatusCode, Uri, header},
    middleware::{self, Next},
    response::{
        IntoResponse, Response, Sse,
        sse::{Event, KeepAlive},
    },
    routing::{get, post, put},
};
use include_dir::{Dir, include_dir};
use serde::{Deserialize, Serialize};
use tokio_stream::{Stream, StreamExt, wrappers::BroadcastStream};
use utoipa::{
    Modify, OpenApi, ToSchema,
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
};

use crate::{AppState, telegram::same_secret, tick};

/// The dashboard API description. `dealbot openapi` prints it; `just api` turns it into the web app's typed client.
#[derive(OpenApi)]
#[openapi(
    info(title = "Dealbot dashboard API"),
    servers((url = "/", description = "Same origin as the dashboard")),
    paths(snapshot, events, run_tick, expire_hold, conversation, update_buyer, update_item, item_photo, update_shop),
    modifiers(&BearerToken),
    security(("token" = []))
)]
pub struct ApiDoc;

struct BearerToken;

impl Modify for BearerToken {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        openapi.info.license = None;
        openapi.info.description = None;
        openapi
            .components
            .get_or_insert_default()
            .add_security_scheme(
                "token",
                SecurityScheme::Http(HttpBuilder::new().scheme(HttpAuthScheme::Bearer).build()),
            );
    }
}

static WEB: Dir = include_dir!("$CARGO_MANIFEST_DIR/../web/dist");

pub fn api(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/api/state", get(snapshot))
        .route("/api/events", get(events))
        .route("/api/tick", post(run_tick))
        .route("/api/buyers/{id}", put(update_buyer))
        .route("/api/buyers/{id}/conversation", get(conversation))
        .route("/api/items/{code}", put(update_item))
        .route("/api/items/{code}/expire-hold", post(expire_hold))
        .route("/api/items/{code}/photos/{index}", get(item_photo))
        .route("/api/shop", put(update_shop))
        .route_layer(middleware::from_fn_with_state(state, authorize))
}

async fn authorize(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let Some(expected) = &state.dashboard_token else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let given = tick::bearer(request.headers()).unwrap_or_default();
    if !same_secret(given.as_bytes(), expected.as_bytes()) {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    next.run(request).await
}

// ---------------------------------------------------------------------------------------------------------------
// Reading. Each document is built as JSON by SQLite. A json_object that passes through a scalar subquery loses its
// JSON type, so every nested subquery is wrapped in json(...).

macro_rules! decision_json {
    () => {
        "json_object('id', d.id, 'created_at', d.created_at, 'buyer_id', d.buyer_id, 'buyer', b.name, 'item', i.code,
           'message_id', d.message_id, 'action', d.action, 'price_quoted', d.price_quoted, 'confidence', d.confidence,
           'answers', json(d.answers),
           'message', (SELECT text FROM messages WHERE id = d.message_id),
           'reply', (SELECT text FROM messages m WHERE m.buyer_id = d.buyer_id AND m.direction = 'out'
                     AND m.id > coalesce(d.message_id, 0) AND m.created_at >= d.created_at - 60 ORDER BY m.id LIMIT 1))"
    };
}

/// Everything the dashboard lists. ponytail: 500 rows per list, filtered in the browser; page on the server past that.
const STATE_SQL: &str = concat!(
    r#"
SELECT json_object(
  'now', unixepoch(),
  'shop', json((SELECT json_object('name', name, 'location', location, 'payment', payment, 'warranty', warranty,
             'bargain_pct', bargain_pct, 'hold_hours', hold_hours, 'quiet_start', quiet_start, 'quiet_end', quiet_end,
             'timezone', timezone) FROM shop)),
  'items', json((SELECT json_group_array(json(x)) FROM (
     SELECT json_object('code', i.code, 'model', i.model, 'brand', i.brand, 'storage', i.storage, 'battery', i.battery,
       'condition', i.condition, 'defects', json(i.defects), 'caption', i.caption, 'photo_count', json_array_length(i.photos),
       'price', i.price, 'floor_price', i.floor_price, 'status', i.status,
       'reserved_by', b.name, 'reserved_by_id', i.reserved_by, 'hold_until', i.hold_until,
       'hold_prompted', json(iif(i.hold_prompted_at IS NULL, 'false', 'true')),
       'interested', (SELECT count(DISTINCT buyer_id) FROM messages WHERE item_id = i.id AND direction = 'in'),
       'created_at', i.created_at, 'sold_at', i.sold_at) AS x
     FROM items i LEFT JOIN buyers b ON b.id = i.reserved_by
     ORDER BY CASE i.status WHEN 'reserved' THEN 0 WHEN 'available' THEN 1 WHEN 'draft' THEN 2 ELSE 3 END, i.id DESC
     LIMIT 500))),
  'buyers', json((SELECT json_group_array(json(x)) FROM (
     SELECT json_object('id', b.id, 'name', b.name, 'channel', b.channel, 'phone', b.phone, 'type', b.type,
       'seriousness', b.seriousness, 'labels', json(b.labels), 'notes', b.notes,
       'created_at', b.created_at, 'last_message_at', b.last_message_at,
       'last_message', (SELECT text FROM messages WHERE buyer_id = b.id ORDER BY id DESC LIMIT 1),
       'last_item', (SELECT i.code FROM messages m JOIN items i ON i.id = m.item_id WHERE m.buyer_id = b.id ORDER BY m.id DESC LIMIT 1),
       'last_action', (SELECT action FROM decisions WHERE buyer_id = b.id ORDER BY id DESC LIMIT 1),
       'needs_you', json(iif(EXISTS (SELECT 1 FROM escalations WHERE buyer_id = b.id AND status = 'open'), 'true', 'false')),
       'waitlisted', json(iif(EXISTS (SELECT 1 FROM waitlist WHERE buyer_id = b.id AND active = 1), 'true', 'false'))) AS x
     FROM buyers b ORDER BY b.last_message_at DESC NULLS LAST, b.id DESC LIMIT 500))),
  'decisions', json((SELECT json_group_array(json(x)) FROM (
     SELECT "#,
    decision_json!(),
    r#" AS x
     FROM decisions d JOIN buyers b ON b.id = d.buyer_id LEFT JOIN items i ON i.id = d.item_id
     ORDER BY d.id DESC LIMIT 50))),
  'matches', json((SELECT json_group_array(json(x)) FROM (
     SELECT json_object('buyer_id', b.id, 'buyer', b.name, 'wants', w.wants_text, 'max_budget', w.max_budget, 'item', i.code,
       'model', i.model, 'score', m.score, 'jev_yes', m.jev_yes, 'notified_at', m.notified_at) AS x
     FROM matches m JOIN waitlist w ON w.id = m.waitlist_id JOIN buyers b ON b.id = w.buyer_id
     JOIN items i ON i.id = m.item_id ORDER BY i.id DESC, m.jev_yes DESC LIMIT 500))),
  'waitlist', json((SELECT json_group_array(json(x)) FROM (
     SELECT json_object('buyer_id', b.id, 'buyer', b.name, 'wants', w.wants_text, 'max_budget', w.max_budget,
       'created_at', w.created_at) AS x
     FROM waitlist w JOIN buyers b ON b.id = w.buyer_id WHERE w.active = 1 ORDER BY w.id DESC LIMIT 500))),
  'escalations', json((SELECT json_group_array(json(x)) FROM (
     SELECT json_object('buyer_id', b.id, 'buyer', b.name, 'item', i.code, 'kind', e.kind, 'question', e.question,
       'created_at', e.created_at) AS x
     FROM escalations e JOIN buyers b ON b.id = e.buyer_id LEFT JOIN items i ON i.id = e.item_id
     WHERE e.status = 'open' ORDER BY e.id DESC LIMIT 100))),
  'followups', json((SELECT json_group_array(json(x)) FROM (
     SELECT json_object('buyer_id', b.id, 'buyer', b.name, 'item', i.code, 'kind', f.kind, 'due_at', f.due_at,
       'attempt', f.attempt) AS x
     FROM followups f JOIN buyers b ON b.id = f.buyer_id LEFT JOIN items i ON i.id = f.item_id
     WHERE f.status = 'pending' ORDER BY f.due_at LIMIT 100)))
)"#
);

const CONVERSATION_SQL: &str = concat!(
    r#"
SELECT json_object(
  'messages', json((SELECT json_group_array(json(x)) FROM (SELECT x FROM (
     SELECT m.id, json_object('id', m.id, 'direction', m.direction, 'text', m.text, 'item', i.code, 'created_at', m.created_at) AS x
     FROM messages m LEFT JOIN items i ON i.id = m.item_id WHERE m.buyer_id = ?1 ORDER BY m.id DESC LIMIT 300) ORDER BY id))),
  'decisions', json((SELECT json_group_array(json(x)) FROM (SELECT x FROM (
     SELECT d.id, "#,
    decision_json!(),
    r#" AS x
     FROM decisions d JOIN buyers b ON b.id = d.buyer_id LEFT JOIN items i ON i.id = d.item_id
     WHERE d.buyer_id = ?1 ORDER BY d.id DESC LIMIT 300) ORDER BY id)))
)"#
);

/// Times are unix seconds. Money is whole rupees.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct DashboardState {
    now: i64,
    shop: Option<Shop>,
    items: Vec<Item>,
    buyers: Vec<Buyer>,
    /// The 50 latest decisions, newest first.
    decisions: Vec<Decision>,
    matches: Vec<Match>,
    waitlist: Vec<WaitlistEntry>,
    escalations: Vec<Escalation>,
    followups: Vec<Followup>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Shop {
    name: String,
    location: Option<String>,
    payment: Option<String>,
    warranty: Option<String>,
    /// Most the bot comes down from the asking price when an item has no floor price, in percent.
    bargain_pct: f64,
    hold_hours: i64,
    quiet_start: String,
    quiet_end: String,
    timezone: String,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Item {
    code: String,
    model: String,
    brand: Option<String>,
    storage: Option<String>,
    battery: Option<String>,
    condition: Option<String>,
    defects: Vec<String>,
    caption: Option<String>,
    photo_count: i64,
    price: i64,
    floor_price: Option<i64>,
    /// draft, available, reserved or sold
    status: String,
    reserved_by: Option<String>,
    reserved_by_id: Option<i64>,
    hold_until: Option<i64>,
    hold_prompted: bool,
    /// Buyers who wrote about this item
    interested: i64,
    created_at: i64,
    sold_at: Option<i64>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Buyer {
    id: i64,
    name: Option<String>,
    /// telegram, instagram or whatsapp
    channel: String,
    phone: Option<String>,
    /// Jev's buyer_type choice
    #[serde(rename = "type")]
    kind: Option<String>,
    /// Jev's intent score (0 to 4)
    seriousness: Option<f64>,
    labels: Vec<String>,
    notes: Option<String>,
    created_at: i64,
    last_message_at: Option<i64>,
    last_message: Option<String>,
    last_item: Option<String>,
    last_action: Option<String>,
    /// An alert about this buyer waits for the seller
    needs_you: bool,
    waitlisted: bool,
}

/// One Jev answer: a choice, a score or a yes probability (noul).
#[derive(Serialize, Deserialize, ToSchema)]
pub struct JevAnswer {
    /// choice, score or noul
    #[serde(rename = "type")]
    kind: String,
    choice: Option<String>,
    score: Option<f64>,
    noul: Option<f64>,
    confidence: Option<f64>,
    /// Score answers: criterion index -> label
    legend: Option<HashMap<String, String>>,
    probabilities: Option<HashMap<String, f64>>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Decision {
    id: i64,
    created_at: i64,
    buyer_id: i64,
    buyer: Option<String>,
    item: Option<String>,
    /// The buyer message this decision answered (none for messages the shop started)
    message_id: Option<i64>,
    action: String,
    price_quoted: Option<i64>,
    confidence: Option<f64>,
    /// Jev's answers by question name (absent for messages the shop started)
    answers: Option<HashMap<String, JevAnswer>>,
    message: Option<String>,
    reply: Option<String>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Match {
    buyer_id: i64,
    buyer: Option<String>,
    wants: String,
    max_budget: Option<i64>,
    item: String,
    model: String,
    /// Pinecone similarity
    score: Option<f64>,
    /// Jev's yes probability that the buyer wants this item
    jev_yes: Option<f64>,
    notified_at: Option<i64>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct WaitlistEntry {
    buyer_id: i64,
    buyer: Option<String>,
    wants: String,
    max_budget: Option<i64>,
    created_at: i64,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Escalation {
    buyer_id: i64,
    buyer: Option<String>,
    item: Option<String>,
    /// question, handoff or deal
    kind: String,
    question: String,
    created_at: i64,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Followup {
    buyer_id: i64,
    buyer: Option<String>,
    item: Option<String>,
    kind: String,
    due_at: i64,
    attempt: i64,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Message {
    id: i64,
    /// in (from the buyer) or out (from the shop)
    direction: String,
    text: String,
    item: Option<String>,
    created_at: i64,
}

/// One buyer's messages (oldest first) and the decisions taken on them.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct Conversation {
    messages: Vec<Message>,
    decisions: Vec<Decision>,
}

/// Everything the dashboard lists.
#[utoipa::path(get, path = "/api/state", operation_id = "getState",
    responses((status = 200, body = DashboardState), (status = 401), (status = 404, description = "No dashboard token configured")))]
async fn snapshot(State(state): State<AppState>) -> Result<Json<DashboardState>, StatusCode> {
    let document: String = sqlx::query_scalar(STATE_SQL)
        .fetch_one(&state.db)
        .await
        .map_err(internal)?;
    serde_json::from_str(&document).map(Json).map_err(internal)
}

/// One buyer's conversation: the latest 300 messages and decisions, oldest first.
#[utoipa::path(get, path = "/api/buyers/{id}/conversation", operation_id = "getConversation",
    params(("id" = i64, Path, description = "Buyer id")),
    responses((status = 200, body = Conversation), (status = 401)))]
async fn conversation(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<Conversation>, StatusCode> {
    let document: String = sqlx::query_scalar(CONVERSATION_SQL)
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(internal)?;
    serde_json::from_str(&document).map(Json).map_err(internal)
}

/// `ready` on connect, then one `changed` event whenever a webhook, tick or dashboard edit finishes; the page reloads
/// on each (a reconnect after a cold boot catches up that way).
#[utoipa::path(get, path = "/api/events", operation_id = "getEvents",
    responses((status = 200, content_type = "text/event-stream", body = String), (status = 401)))]
async fn events(
    State(state): State<AppState>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let changes = BroadcastStream::new(state.events.subscribe())
        .map(|_| Ok(Event::default().event("changed").data("changed")));
    let ready = tokio_stream::once(Ok(Event::default().event("ready").data("ready")));
    Sse::new(ready.chain(changes)).keep_alive(KeepAlive::default())
}

/// A listing photo (JPEG) from Telegram. 404 when the item has no such photo or no file connector is configured.
#[utoipa::path(get, path = "/api/items/{code}/photos/{index}", operation_id = "getItemPhoto",
    params(("code" = String, Path, description = "Item code"), ("index" = usize, Path, description = "Photo number, from 0")),
    responses((status = 200, content_type = "image/jpeg", body = Vec<u8>), (status = 401), (status = 404)))]
async fn item_photo(
    State(state): State<AppState>,
    Path((code, index)): Path<(String, usize)>,
) -> Result<Response, StatusCode> {
    let telegram = state.telegram.as_ref().ok_or(StatusCode::NOT_FOUND)?;
    let photos: Option<String> = sqlx::query_scalar("SELECT photos FROM items WHERE code = ?")
        .bind(&code)
        .fetch_optional(&state.db)
        .await
        .map_err(internal)?;
    let photos: Vec<String> =
        serde_json::from_str(&photos.ok_or(StatusCode::NOT_FOUND)?).map_err(internal)?;
    let file_id = photos.get(index).ok_or(StatusCode::NOT_FOUND)?;
    let bytes = telegram
        .download(file_id)
        .await
        .map_err(internal)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok((
        [
            (header::CONTENT_TYPE, "image/jpeg"),
            (header::CACHE_CONTROL, "private, max-age=86400"),
        ],
        bytes,
    )
        .into_response())
}

// ---------------------------------------------------------------------------------------------------------------
// Writing. Every edit pings open dashboards.

type Rejection = (StatusCode, String);

fn reject(message: &str) -> Rejection {
    (StatusCode::UNPROCESSABLE_ENTITY, message.to_owned())
}

fn changed(state: &AppState) -> StatusCode {
    let _ = state.events.send(());
    StatusCode::NO_CONTENT
}

/// The seller's labels and notes on a buyer.
#[derive(Deserialize, ToSchema)]
pub struct BuyerUpdate {
    /// Up to 10 labels, 1 to 24 characters each, e.g. "prospect"
    labels: Vec<String>,
    notes: Option<String>,
}

/// Up to 10 distinct labels of 1 to 24 characters, trimmed and lowercased, in the given order.
fn clean_labels(labels: &[String]) -> Result<Vec<String>, &'static str> {
    let mut out: Vec<String> = Vec::new();
    for label in labels {
        let label = label.trim().to_lowercase();
        if label.is_empty() || label.chars().count() > 24 {
            return Err("Labels are 1 to 24 characters");
        }
        if !out.contains(&label) {
            out.push(label);
        }
    }
    if out.len() > 10 {
        return Err("At most 10 labels");
    }
    Ok(out)
}

/// Sets a buyer's labels and notes.
#[utoipa::path(put, path = "/api/buyers/{id}", operation_id = "updateBuyer",
    params(("id" = i64, Path, description = "Buyer id")), request_body = BuyerUpdate,
    responses((status = 204), (status = 401), (status = 404), (status = 422, body = String)))]
async fn update_buyer(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(update): Json<BuyerUpdate>,
) -> Result<StatusCode, Rejection> {
    let labels = clean_labels(&update.labels).map_err(reject)?;
    let notes = update
        .notes
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty());
    let updated = sqlx::query("UPDATE buyers SET labels = ?, notes = ? WHERE id = ?")
        .bind(serde_json::to_string(&labels).map_err(internal_rejection)?)
        .bind(notes)
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(internal_rejection)?
        .rows_affected();
    if updated == 0 {
        return Err((StatusCode::NOT_FOUND, "No such buyer".into()));
    }
    Ok(changed(&state))
}

/// An item's listing facts and prices. The status changes only through the seller's Telegram commands.
#[derive(Deserialize, ToSchema)]
pub struct ItemUpdate {
    model: String,
    brand: Option<String>,
    storage: Option<String>,
    battery: Option<String>,
    condition: Option<String>,
    defects: Vec<String>,
    caption: Option<String>,
    price: i64,
    floor_price: Option<i64>,
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
}

/// Edits an item's facts and prices. Buyers get the new facts from their next message on.
#[utoipa::path(put, path = "/api/items/{code}", operation_id = "updateItem",
    params(("code" = String, Path, description = "Item code")), request_body = ItemUpdate,
    responses((status = 204), (status = 401), (status = 404), (status = 422, body = String)))]
async fn update_item(
    State(state): State<AppState>,
    Path(code): Path<String>,
    Json(update): Json<ItemUpdate>,
) -> Result<StatusCode, Rejection> {
    let model = update.model.trim();
    if model.is_empty() {
        return Err(reject("The model is required"));
    }
    if update.price <= 0 {
        return Err(reject("The price must be more than 0"));
    }
    if update
        .floor_price
        .is_some_and(|floor| floor <= 0 || floor > update.price)
    {
        return Err(reject("The floor price must be between 1 and the price"));
    }
    let defects: Vec<&str> = update
        .defects
        .iter()
        .map(|d| d.trim())
        .filter(|d| !d.is_empty())
        .collect();
    let updated = sqlx::query(
        "UPDATE items SET model = ?, brand = ?, storage = ?, battery = ?, condition = ?, defects = ?, caption = ?,
         price = ?, floor_price = ? WHERE code = ?",
    )
    .bind(model)
    .bind(blank_to_none(update.brand))
    .bind(blank_to_none(update.storage))
    .bind(blank_to_none(update.battery))
    .bind(blank_to_none(update.condition))
    .bind(serde_json::to_string(&defects).map_err(internal_rejection)?)
    .bind(blank_to_none(update.caption))
    .bind(update.price)
    .bind(update.floor_price)
    .bind(&code)
    .execute(&state.db)
    .await
    .map_err(internal_rejection)?
    .rows_affected();
    if updated == 0 {
        return Err((StatusCode::NOT_FOUND, "No such item".into()));
    }
    Ok(changed(&state))
}

/// The shop profile and selling rules.
#[derive(Deserialize, ToSchema)]
pub struct ShopUpdate {
    name: String,
    location: Option<String>,
    payment: Option<String>,
    warranty: Option<String>,
    /// 0 to 50
    bargain_pct: f64,
    /// 1 to 72
    hold_hours: i64,
    /// HH:MM
    quiet_start: String,
    /// HH:MM
    quiet_end: String,
}

/// "21:30" -> true. Hours 00-23, minutes 00-59.
fn valid_time(time: &str) -> bool {
    let bytes = time.as_bytes();
    bytes.len() == 5
        && bytes[2] == b':'
        && matches!((time[..2].parse::<u8>(), time[3..].parse::<u8>()), (Ok(h), Ok(m)) if h < 24 && m < 60)
}

/// Saves the shop profile and selling rules.
#[utoipa::path(put, path = "/api/shop", operation_id = "updateShop", request_body = ShopUpdate,
    responses((status = 204), (status = 401), (status = 422, body = String)))]
async fn update_shop(
    State(state): State<AppState>,
    Json(update): Json<ShopUpdate>,
) -> Result<StatusCode, Rejection> {
    let name = update.name.trim();
    if name.is_empty() {
        return Err(reject("The shop name is required"));
    }
    if !(0.0..=50.0).contains(&update.bargain_pct) {
        return Err(reject("The bargain margin must be 0 to 50%"));
    }
    if !(1..=72).contains(&update.hold_hours) {
        return Err(reject("A hold lasts 1 to 72 hours"));
    }
    if !valid_time(&update.quiet_start) || !valid_time(&update.quiet_end) {
        return Err(reject("Quiet hours are times like 22:00"));
    }
    sqlx::query(
        "INSERT INTO shop (id, name, location, payment, warranty, bargain_pct, hold_hours, quiet_start, quiet_end)
         VALUES (1, ?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (id) DO UPDATE SET name = excluded.name, location = excluded.location, payment = excluded.payment,
           warranty = excluded.warranty, bargain_pct = excluded.bargain_pct, hold_hours = excluded.hold_hours,
           quiet_start = excluded.quiet_start, quiet_end = excluded.quiet_end",
    )
    .bind(name)
    .bind(blank_to_none(update.location))
    .bind(blank_to_none(update.payment))
    .bind(blank_to_none(update.warranty))
    .bind(update.bargain_pct)
    .bind(update.hold_hours)
    .bind(&update.quiet_start)
    .bind(&update.quiet_end)
    .execute(&state.db)
    .await
    .map_err(internal_rejection)?;
    Ok(changed(&state))
}

/// Runs scheduled work now (hold prompts, due follow-ups).
#[utoipa::path(post, path = "/api/tick", operation_id = "runTick",
    responses((status = 200, body = tick::Summary), (status = 401)))]
async fn run_tick(State(state): State<AppState>) -> Result<Json<tick::Summary>, StatusCode> {
    let Some(telegram) = &state.telegram else {
        return Err(StatusCode::NOT_FOUND);
    };
    tick::run(&state, telegram)
        .await
        .map(Json)
        .map_err(internal)
}

/// Demo shortcut: ends a hold now and runs the tick, so the seller gets the "did they come?" prompt.
#[utoipa::path(post, path = "/api/items/{code}/expire-hold", operation_id = "expireHold",
    params(("code" = String, Path, description = "Item code, e.g. P001")),
    responses((status = 200, body = tick::Summary), (status = 401), (status = 409, description = "The item is not reserved")))]
async fn expire_hold(
    State(state): State<AppState>,
    Path(code): Path<String>,
) -> Result<Json<tick::Summary>, StatusCode> {
    let ended = sqlx::query(
        "UPDATE items SET hold_until = unixepoch() - 1 WHERE code = ? AND status = 'reserved'",
    )
    .bind(&code)
    .execute(&state.db)
    .await
    .map_err(internal)?
    .rows_affected();
    if ended == 0 {
        return Err(StatusCode::CONFLICT);
    }
    run_tick(State(state)).await
}

fn internal(error: impl std::fmt::Display) -> StatusCode {
    tracing::error!(%error, "dashboard request failed");
    StatusCode::INTERNAL_SERVER_ERROR
}

fn internal_rejection(error: impl std::fmt::Display) -> Rejection {
    (internal(error), "Something went wrong".into())
}

/// Serves the built web app under `/dashboard`; unknown paths get index.html.
pub async fn web(uri: Uri) -> Response {
    let path = uri
        .path()
        .trim_start_matches("/dashboard")
        .trim_start_matches('/');
    let Some(index) = WEB.get_file("index.html") else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "dashboard not built: run just setup",
        )
            .into_response();
    };
    let (file, cache) = match WEB.get_file(path) {
        Some(file) if path.starts_with("assets/") => (file, "public, max-age=31536000, immutable"),
        Some(file) => (file, "no-cache"),
        None => (index, "no-cache"),
    };
    let kind = match file.path().extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript",
        Some("css") => "text/css",
        Some("svg") => "image/svg+xml",
        Some("woff2") => "font/woff2",
        Some("png") => "image/png",
        _ => "application/octet-stream",
    };
    (
        [(header::CONTENT_TYPE, kind), (header::CACHE_CONTROL, cache)],
        file.contents(),
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::{clean_labels, valid_time};

    #[test]
    fn labels_are_trimmed_lowercased_and_distinct() {
        let given = [
            " Prospect ".to_owned(),
            "VIP".to_owned(),
            "prospect".to_owned(),
        ];
        assert_eq!(
            clean_labels(&given),
            Ok(vec!["prospect".to_owned(), "vip".to_owned()])
        );
        assert!(clean_labels(&[" ".to_owned()]).is_err());
        assert!(clean_labels(&["x".repeat(25)]).is_err());
        let many: Vec<String> = (0..11).map(|n| n.to_string()).collect();
        assert!(clean_labels(&many).is_err());
    }

    #[test]
    fn quiet_hours_are_hh_mm() {
        for ok in ["00:00", "08:00", "23:59"] {
            assert!(valid_time(ok), "{ok}");
        }
        for bad in ["24:00", "8:00", "12:60", "ab:cd", "1200"] {
            assert!(!valid_time(bad), "{bad}");
        }
    }
}
