# Dealbot — Technical Design

> Companion to [the PRD](./2026-11-28-prd.md) · Draft v1 · 28 Nov 2026
> Runtime: **one Fly.io Sprite** · Language: **Rust** (toolchain pinned in `rust-toolchain.toml`) · Repo rules: `AGENTS.md`

---

## 1. Architecture

```
 Buyers (Telegram; Instagram later)            Seller (Telegram control chat)
            │                                              │
            └──────────── HTTPS webhooks ──────────────────┘
                                 ▼
  ┌──────────────── Sprite "dealbot" (https://dealbot-<org>.sprites.app) ─────────┐
  │  Service "app"  (dealbot binary, port 8080, wakes on request)                 │
  │                                                                               │
  │   POST /webhook/telegram ──► router ──► seller command | buyer message        │
  │                                              │                                │
  │      buyer pipeline:  load profile+history → Jev decide → policy (code)       │
  │                       → Claude write → send → save                           │
  │                                                                               │
  │   POST /tick   ──► due holds · follow-ups · digests                           │
  │   GET  /dashboard  ──► live Jev panel (HTML + SSE)                            │
  │                                                                               │
  │   /home/sprite/dealbot/data/dealbot.db   (SQLite, persistent disk)            │
  └───────────────────────────────┬───────────────────────────────────────────────┘
                                  ▼  no secrets on the Sprite
              Sprites gateway  https://api.sprites.dev/v1/gateway/<provider>/<conn>/<path>
              ├─ typesafe   → api.typesafe.ai   (Jev decisions)
              ├─ anthropic  → api.anthropic.com (Claude replies, listing extraction)
              ├─ pinecone   → Pinecone          (waitlist similarity)
              └─ custom api → api.telegram.org  (send messages / files)

  External scheduler (GitHub Actions cron, every 10 min) ──► POST /tick
```

**Key ideas**
- **One process, one DB file.** No queue, no Redis, no separate worker.
- **Jev decides, Claude talks, code enforces.** Every buyer turn = one Jev call (all questions in parallel) + at most one Claude call. Code applies the policy (thresholds, guardrails, state transitions).
- **Sprite sleeps when idle.** Webhooks wake it (0.1–2 s). Nothing relies on in-process timers; all scheduled work is rows in the DB processed by `/tick`.
- **Dashboard = full state on load, SSE for deltas.** `GET /api/state` returns the whole current DB state and the stream starts with a `ready` event that reloads it, so a refresh or a reconnect after a cold boot never shows an empty panel. The generated SSE client reconnects on its own. An open SSE tab keeps the Sprite awake (open TCP connections count as activity), which is good during the demo; close it afterwards to stop compute billing.

## 2. Stack

| Concern | Choice | Notes |
|---|---|---|
| Language | **Rust**, edition 2024, toolchain pinned in `rust-toolchain.toml` | Built on the Sprite (rustup, 8 vCPUs); one stripped binary |
| HTTP | **axum** + **tokio** | Webhooks, tick, dashboard, SSE |
| DB | **SQLite** via **sqlx** (runtime queries, embedded migrations) | WAL, busy timeout, foreign keys set in `SqliteConnectOptions` |
| Serialization | **serde** / **serde_json**; **schemars** for Claude structured-output schemas | |
| Decisions | **Jev** via `reqwest` to `POST /v1/systemone` (gateway) | No Rust SDK: small serde types for request/answers |
| Writer (LLM) | **OpenAI `gpt-5.4-mini`** via `reqwest` to `POST /v1/responses` (OpenAI connector), strict `json_schema` output | Hackathon choice (no Anthropic key yet); Claude (§7.1) can replace it |
| Vectors | **Pinecone** integrated-embedding index, model `multilingual-e5-large`, REST via `reqwest` | Handles mixed-language "wants" text |
| Telegram | `reqwest` to the Bot API through the Custom API connector | **teloxide** if the token must live on the Sprite (§5.4) |
| Dashboard | **React 19** (Vite, Tailwind 4, shadcn base-nova, TanStack Query) in `apps/web`, embedded in the binary; typed client generated from **utoipa** OpenAPI by **hey-api** | Full state on load + SSE |
| Logs | **tracing** + `tracing-subscriber` (`RUST_LOG`) | Service log at `/.sprite/logs/services/app.log` |
| Tasks | **just** | `just dev / test / check / deploy` |
| Scheduler | `POST /tick` (dashboard button P0; GitHub cron P1) | Wakes the Sprite |

## 3. Sprite setup

One script does it: `deploy/sprite-setup.sh` ([`deploy/README.md`](../../deploy/README.md)). In short:

```bash
sprite login
sprite create dealbot
# on the Sprite: rustup with the pinned toolchain; code arrives via git archive | sprite exec --stdin
sprite exec -s dealbot -- sprite-env services create app \
  --cmd /home/sprite/dealbot/target/release/dealbot --dir /home/sprite/dealbot \
  --env DEALBOT_LISTEN=0.0.0.0:8080,DEALBOT_DATABASE_PATH=/home/sprite/dealbot/data/dealbot.sqlite,RUST_LOG=info \
  --http-port 8080
sprite config update -s dealbot --url-auth public
sprite info -s dealbot                         # URL: https://dealbot-yj77.sprites.app
```
After that, `just deploy` (committed HEAD → build on the Sprite → restart → smoke test). Migrations run at startup.

**Lifecycle facts that shape the design** (from Fly docs)
- Idle ~30 s → *warm* (processes frozen, resume in 100–500 ms) → later *cold* (processes dropped, 1–2 s boot; Service restarts).
- Disk persists; memory, open TCP connections and `/tmp` scratch do not.
- Only one Service can own the HTTP port.
- Logs: `/.sprite/logs/services/app.log`.
- Before recording the demo: `sprite checkpoint create` (roll back with `sprite restore`).

## 4. Connectors

### 4.1 Setup (Fly dashboard → org → Connectors → Add connection)
| Connector | Credential style | Upstream | Used for |
|---|---|---|---|
| **TypeSafe AI** | Bring your own key | `https://api.typesafe.ai` | `POST /v1/systemone` |
| **OpenAI** | Bring your own key | `https://api.openai.com` | `POST /v1/responses` (writer) |
| *(later)* Anthropic | Bring your own key | `https://api.anthropic.com` | `POST /v1/messages` |
| **Pinecone** | Bring your own key | Pinecone API | index create / upsert / search |
| **Custom API "telegram"** | Base URL `https://api.telegram.org`, auth URL path, template `/bot{token}` | Telegram Bot API | `sendMessage`, `sendPhoto`, `getFile`, `setWebhook` |
| *(P2)* Custom API "meta" | Base URL `https://graph.facebook.com`, token in query/header | Meta Graph API | Instagram DMs/posts |

**Access policy** for each: *Name prefix* = `dealbot` (deny-by-default otherwise). Optionally restrict endpoints via the Connectors API (e.g. TypeSafe: `/v1/*` only).

### 4.2 Calling from the Sprite
Gateway URL shape: `https://api.sprites.dev/v1/gateway/<provider>/<connection_id>/<path>`
No `Authorization` header — the gateway identifies the calling Sprite by Fly's request signature and attaches the stored credential.

Config (env on the Service, **not secrets**):
```
GW=https://api.sprites.dev/v1/gateway
TYPESAFE_BASE=$GW/typesafe/<conn_id>
ANTHROPIC_BASE=$GW/anthropic/<conn_id>
PINECONE_BASE=$GW/pinecone/<conn_id>
TELEGRAM_BASE=$GW/custom/<conn_id>          # exact path from the connector page
SELLER_TELEGRAM_ID=<your numeric chat id>
TELEGRAM_WEBHOOK_SECRET=<random string>     # only value that is secret-ish; see §10
TICK_TOKEN=<random string>
```

```rust
// apps/server/src/providers/: one file per provider, one shared client.
let http = reqwest::Client::builder().timeout(Duration::from_secs(20)).build()?;
// Jev: POST {DEALBOT_TYPESAFE_BASE}/v1/systemone   body = SystemOneRequest (serde), no auth header
// Claude: POST {DEALBOT_ANTHROPIC_BASE}/v1/messages  body = MessagesRequest (serde), "anthropic-version" header
```
> ⚠️ Verify in the **Gateway Playground** first that requests without an API key header are accepted and forwarded with the stored credential. There are no official Rust SDKs for these providers, so we send the documented JSON directly.

### 4.3 Verification checklist (do before coding each step)
- [ ] TypeSafe: `POST /v1/systemone` with a one-question noul → 200
- [ ] Anthropic: `POST /v1/messages` minimal → 200
- [ ] Pinecone: list indexes → 200; then upsert/search against the **index data-plane host** (see §7.3)
- [ ] Telegram: `getMe` → 200 (confirms token-in-path placement works as `/bot<token>/getMe`)

## 5. Message pipeline

### 5.1 Telegram webhook
- `setWebhook(url=https://dealbot-<org>.sprites.app/webhook/telegram, secret_token=TELEGRAM_WEBHOOK_SECRET)`
- Handler rejects requests without a matching `X-Telegram-Bot-Api-Secret-Token` header.
- **Process fully, then return 200.** Don't reply first and process afterwards: the Sprite can pause once the request ends. Our pipeline targets < 5 s, well within Telegram's timeout.
- **Dedupe:** `INSERT OR IGNORE INTO processed_updates(update_id)`; if no row was inserted, return 200 and stop. Telegram retries on errors, and retries can arrive out of order, so a single "last seen" number isn't enough.
- **Latency budget:** Jev + Claude must total < 5 s. Benchmark both in Step 0. If Opus at low effort is too slow, switch the reply model to `claude-sonnet-5-5` or `claude-haiku-5-5` (one constant in `providers/claude.rs`).

### 5.2 Routing
```
from.id == SELLER_TELEGRAM_ID  → seller pipeline (commands, listing, approvals, replies to escalations)
otherwise                      → buyer pipeline
callback_query                 → button actions (Send / Edit / Skip / Mark sold / Release / Take over)
```

### 5.3 Buyer pipeline
```
1. INSERT OR IGNORE processed_updates → duplicate? stop
2. upsert buyer; append message to messages
3. if buyer.paused_until > now → forward to seller, stop          (takeover)
4. resolve item: #code in text | forwarded post caption | last discussed item | ask
5. offer     = parse_offer_amount(text)                              (deterministic: 48k, 48,000, 48000, 48 hajar)
6. state = { item (public fields + status), buyer profile, last 12 messages, pending (awaiting_waitlist?), shop rules (no floor price) }
7. decisions = Jev(state, QUESTIONS)                               (§6)
8. action    = policy(decisions, item, buyer, offer)               (§6.3) — pure function, unit-tested
9. side effects that need no extracted text: reserve / backup queue / schedule follow-up / alert seller / open escalation
10. { reply, extracted } = Claude(action, facts, buyer style)      (§7.1) — skipped if action = hand_to_seller
11. guard(reply)                                                   (§7.1) → regenerate once → else escalate
12. persist extracted: reservation details (name, time, area) on the item · waitlist row + Pinecone upsert · buyer.wants_text/phone
13. send; save decisions (for dashboard + history); push SSE event
```

**Two-turn waitlist capture (prevents a loop on sold items):**
- Turn 1 (item sold, buyer asks): action `offer_waitlist` → soft "sorry, it's sold" reply, and set `buyers.awaiting_waitlist_for_item_id`.
- Turn 2: if the flag is set and Jev's `states_wants ≥ 0.6` → action `save_waitlist_and_confirm`: Claude returns `extracted.wants_text` / `max_budget`, we upsert SQLite + Pinecone and confirm. The flag is cleared after this turn either way (so "no thanks" doesn't keep re-triggering it).

### 5.4 Telegram client
Telegram's URL format is `https://api.telegram.org/bot<token>/<method>`. The Custom API connector supports this directly: base URL `https://api.telegram.org`, `auth_method: url_path`, `auth_url_path_template: /bot{token}`. The Sprite calls `DEALBOT_TELEGRAM_BASE/<method>`.
**Fallback if the connector can't produce the `/bot<token>/` prefix:** keep the bot token as a Service env var and use **teloxide** directly (one secret on the Sprite, documented as a known deviation).

## 6. Jev (decisions)

### 6.1 Request
Endpoint: `POST /v1/systemone` · model `jev-latest` · all questions evaluated in parallel, independently.

```json
{
  "model": "jev-latest",
  "state": {
    "item": { "code": "P042", "model": "iPhone 13", "storage": "128GB", "battery": "89%", "price": 52000, "status": "available" },
    "buyer": { "type": "researcher", "seriousness": 2.1, "wants": "iPhone 13, ≤55k", "past_purchases": 1 },
    "last_messages": [
      { "from": "buyer", "text": "battery kati cha?" },
      { "from": "shop",  "text": "89% health, works perfectly 👍" },
      { "from": "buyer", "text": "ok can I come see it today evening? cash ma dinchu" }
    ]
  },
  "questions": {
    "buyer_type": {
      "type": "choice",
      "instructions": "Which kind of buyer is this, based on the whole conversation?",
      "criteria": {
        "ready_buyer": "Talks about meeting, paying, picking up or a specific time",
        "researcher": "Asks about condition, battery, authenticity, compares options",
        "bargainer": "Mostly pushes for a lower price",
        "window_shopper": "Vague or one-off questions, no follow-through",
        "returning": "Has bought before or refers to a past purchase"
      }
    },
    "intent": {
      "type": "score",
      "instructions": "How likely is this buyer to buy this item soon?",
      "criteria": ["Just browsing", "Curious", "Interested", "Serious, comparing", "Ready to pay today"]
    },
    "next_action": {
      "type": "choice",
      "instructions": "What should the shop do next with this buyer?",
      "criteria": {
        "answer_question": "Buyer asked something answerable from the item facts",
        "send_proof": "Buyer doubts condition, battery or authenticity",
        "hold_price_offer_extras": "Buyer pushes below an acceptable price",
        "reserve_and_alert": "Buyer is ready to buy: location, payment or time",
        "offer_backup_queue": "Item is reserved and buyer still wants it",
        "offer_waitlist": "Item is sold or unavailable and buyer wants something similar",
        "hand_to_seller": "Unclear, sensitive, upset, or needs the owner"
      }
    },
    "follow_up": {
      "type": "choice",
      "instructions": "If the buyer goes quiet now, when should the shop follow up?",
      "criteria": { "in_2h": "Hot, about to decide", "tonight": "Interested, active in evenings", "tomorrow": "Needs time", "never": "Not interested or already done" }
    },
    "wants_human": { "type": "noul", "instructions": "Is the buyer asking to talk to the owner or a real person?" },
    "upset":       { "type": "noul", "instructions": "Is the buyer annoyed, angry or complaining?" },
    "lowballing":  { "type": "noul", "instructions": "Is the buyer repeatedly offering far below the asking price?" },
    "unknown_fact":{ "type": "noul", "instructions": "Did the buyer ask about a detail that is not in the item facts?" },
    "states_wants":{ "type": "noul", "instructions": "In their latest message, does the buyer describe the phone they want or their budget?" }
  }
}
```

> Jev returns only choices, scores and yes/no probabilities. It **cannot extract numbers or text** (offer amounts, names, budgets). Offers come from `parse_offer_amount()` before the policy runs, and free-text fields come from Claude's `extracted` output (§7.1).

### 6.2 Response (shape per TypeSafe docs)
```json
{
  "model": "jev-latest",
  "answers": {
    "buyer_type":  { "type": "choice", "choice": "ready_buyer", "confidence": 0.81, "probabilities": { "ready_buyer": 0.88, "researcher": 0.09, "...": 0.03 } },
    "intent":      { "type": "score",  "score": 3.6, "confidence": 0.64, "probabilities": { "0": 0.0, "1": 0.02, "2": 0.08, "3": 0.2, "4": 0.7 } },
    "next_action": { "type": "choice", "choice": "reserve_and_alert", "confidence": 0.77, "probabilities": { "...": 0 } },
    "wants_human": { "type": "noul", "noul": 0.04 }
  },
  "usage": { "input_tokens": 0, "output_tokens": 0 }
}
```

### 6.3 Policy (code, not model)
| Rule | Condition | Effect |
|---|---|---|
| Escalate | `wants_human ≥ 0.6` or `upset ≥ 0.6` | `hand_to_seller`, pause agent for buyer |
| Unsure | `next_action.confidence < 0.5` | Seller approval card with top-2 options |
| Unknown fact | `unknown_fact ≥ 0.6` | Reply "let me check"; open an `escalations` row and ask the seller; the seller's Telegram reply (matched by `reply_to_message.message_id`, or the only open escalation) is relayed to the buyer and saved to `items.extra_facts` |
| Reserve | `next_action = reserve_and_alert` and item `available` | Transaction: set `reserved`, `hold_until = now + 3h`, alert seller |
| Already reserved | item `reserved` by someone else | Force `offer_backup_queue` |
| Waitlist reply | `awaiting_waitlist_for_item_id` set and `states_wants ≥ 0.6` | `save_waitlist_and_confirm` (checked **before** the Sold rule) |
| Sold | item `sold` | Force `offer_waitlist` (soft reply), set the awaiting flag |
| Price | `offer` (from `parse_offer_amount`) < `floor_price` | Force `hold_price_offer_extras`; floor never sent to Claude |
| Follow-up | `follow_up ≠ never` and `count < 2` | Insert `followups` row with `due_at` (respect quiet hours, IG 24h window) |
| Auto mode | `intent.score ≥ seller.auto_threshold` and confidence ≥ 0.6 | Act without approval |

Seriousness shown to the seller = `round(intent.score / 4 * 100)`.
Thresholds live in one `crates/dealbot/src/policy.rs` constants block (tune during the demo dry-run).

**Fallback without Jev:** same questions as a Claude structured-output call returning `{choice, confidence}` per question; policy code unchanged.

## 7. Writer model, Pinecone

> **Hackathon build:** the writer is OpenAI `gpt-5.4-mini` (Responses API, `reasoning.effort: "low"`, `text.format` = strict `json_schema` for `{ reply, extracted }`), through the OpenAI connector. Measured from the Sprite: 2.2 s per reply (gpt-4.1-mini 1.6 s, but rougher Nepali); Jev 0.3–0.6 s. Everything below about prompts, the JSON brief, extraction and the guard applies unchanged; only the transport differs. The Claude settings are kept for when an Anthropic key is added.

### 7.1 Claude — writing replies
- No official Rust SDK: `reqwest` + serde types for the Messages API request/response fields we use.
- Model `claude-opus-5-5`, `output_config.effort: "low"` (chat latency), `max_tokens ≈ 1024`; server-side fallbacks enabled (`betas: ["server-side-fallback-2026-07-01"]`, `fallbacks: "default"`) — check `stop_reason` before reading content.
- **System prompt (stable → prompt-cached):** shop profile, tone examples, guardrails (PRD §9). No floor price, no internal notes.
- **Messages:** recent conversation, then a final user turn containing a JSON brief:
  `{ "action": "send_proof", "facts": {...public item fields...}, "buyer_style": {...}, "extras_allowed": ["cover","charger"] }`
- **Output:** structured JSON `{ reply, extracted? }`, where `extracted` = `{ wants_text?, max_budget?, brand?, buyer_name?, pickup_time?, area?, phone? }`, filled on reservation and waitlist turns. `reply` is ≤ 3 short sentences unless the buyer wrote long.
- **Guard (code), narrow so it doesn't misfire on "5pm", "3 hours" or "iPhone 13":**
  - Block the floor price in any normalised form (`48000`, `48,000`, `48k`, `48 hajar`).
  - Block item codes (`#P\d+`) other than the current item's.
  - Check only currency-like amounts (4+ digits, or a number with `k`/`hajar`) against the allowed prices: asking price, an accepted offer, the buyer's own offer.
  - Fail → regenerate once → escalate to the seller.

### 7.2 Claude — listing extraction (seller flow)
- Input: seller text + photos (Telegram `getFile` → base64 image blocks).
- **One call**, structured output (`output_config.format` JSON schema from a serde struct via schemars): `model, brand, storage, ram?, battery_health?, condition, defects[], price, floor_price, accessories[], caption`. The caption is written in the seller's tone in the same call.
- The seller confirms or edits before the item becomes `available`.

### 7.3 Pinecone — waitlist matching
- **Index:** `dealbot-waitlist`, integrated embedding, model `multilingual-e5-large`, field map `text → wants_text`, namespace `waitlist`.
- **Record:** `{ id: "wl_<id>", wants_text: "iPhone 13 or 13 Pro, 128GB+, budget 55k", max_budget: 55000, has_budget: true, brand: "apple", active: true }`. With no budget stated, store `max_budget: 9999999, has_budget: false` so the budget filter doesn't silently drop the buyer.
- **On item available:** search with the item description, `top_k 10`, filter `{ active: true, max_budget: { $gte: price * 0.95 } }` → **no strict score cut-off** (only drop the clearly unrelated, score < ~0.6; calibrate on seed data) → **Jev noul** per candidate: "Would this buyer want this phone?" (state = buyer wants + item) → notify those ≥ 0.7, sorted by seriousness. Pinecone gives recall, Jev gives precision. (e5 models put most scores in a narrow high band, so a fixed 0.80 cut-off is unreliable for short mixed-language text.)
- REST: upsert `POST /records/namespaces/{ns}/upsert`, search `POST /records/namespaces/{ns}/search` on the **index host**.
  ⚠️ The index host differs from the control-plane host. If the Pinecone connector only proxies the control plane, add a **Custom API connector** with base URL = index host and header `Api-Key`.

## 8. Data model (SQLite, sqlx migrations)

Authoritative schema: `crates/platform/migrations/20261128150000_initial.sql` (times are unix seconds, JSON is TEXT, flags are 0/1). The summary below is for reading.

```
shop        (id=1, name, location, payment, warranty, tone_examples JSON, bargain_pct, bargain_abs,
             hold_hours=3, auto_mode bool, auto_threshold, quiet_start, quiet_end)
items       (id, code UNIQUE, model, brand, storage, battery, condition, defects JSON, price, floor_price,
             photos JSON(file_ids), caption, status CHECK in (draft,available,reserved,sold),
             reserved_by → buyers.id, hold_until, hold_prompted_at, reservation JSON(name, time, area),
             extra_facts JSON, sold_at, created_at)
buyers      (id, channel, channel_user_id, name, phone, language, style JSON, type, seriousness,
             wants_text, paused_until, awaiting_waitlist_for_item_id, created_at, last_message_at)
             UNIQUE(channel, channel_user_id)
messages    (id, buyer_id, item_id?, direction in (in,out), text, raw JSON, created_at)
decisions   (id, buyer_id, item_id?, message_id, answers JSON, action, confidence, approved_by_seller?, created_at)
backup_queue(item_id, buyer_id, position, notified_at)          PK(item_id, buyer_id)
waitlist    (id, buyer_id, wants_text, max_budget, pinecone_id, active, created_at)
matches     (waitlist_id, item_id, score, jev_yes, notified_at)  PK(waitlist_id, item_id)
followups   (id, buyer_id, item_id, due_at, kind, status in (pending,sent,cancelled), attempt)
approvals   (id, buyer_id, decision_id, proposed_action, proposed_text, status, telegram_message_id)
escalations (id, buyer_id, item_id, question, telegram_message_id, answer, status in (open,answered), created_at)
processed_updates (update_id INTEGER PRIMARY KEY, created_at)
```

**On startup** (`dealbot_platform::database::open`): WAL, `busy_timeout = 5 s`, foreign keys on, so reading from `sqlite3` on the CLI never gives `SQLITE_BUSY`; then embedded migrations run. Every multi-row change (item transition, waitlist save, tick jobs) runs in one sqlx transaction (`pool.begin()`), with no network call inside it.

**Item state machine** (`dealbot::item::ItemStatus::can_move_to`, then a guarded `UPDATE … WHERE status = ?` in a transaction):
```
draft → available            (seller confirms)
available → reserved         (policy: reserve)        guard: reserved_by null
reserved → available         (release / hold expired + seller confirms) → notify backup_queue[0]
available|reserved → sold    (seller only)            → notify backup queue, close follow-ups
```

## 9. Scheduled work (`POST /tick`)
- Auth: `Authorization: Bearer TICK_TOKEN`.
- Runs (idempotent, each in a transaction):
  1. Holds past `hold_until` with `hold_prompted_at IS NULL` → ask seller "Sold / Release?" and set `hold_prompted_at` (so it asks only once).
  2. `followups` with `due_at ≤ now` and `status = pending` → re-ask Jev with current state → send via Claude or cancel.
  3. Daily digest at the seller's evening hour.
- Triggered by:
  - **P0:** the end of every webhook, plus a **"Run tick / Expire hold"** button on `/dashboard` (no waiting on cron timing in the demo).
  - **P1:** GitHub Actions `on: schedule: cron: "*/10 * * * *"` → `curl -X POST`. GitHub cron can lag a few minutes, which is fine for holds and follow-ups.

## 10. Security
| Area | Measure |
|---|---|
| Provider credentials | Only in Fly connectors; Sprite holds none (except the Telegram fallback in §5.4) |
| Public URL | Every route authenticated: Telegram secret header; `/tick` bearer token; `/dashboard` behind a token query param or switch URL auth back to `sprite` after the demo |
| Seller commands | Only from `SELLER_TELEGRAM_ID` |
| Prompt injection from buyers | Buyer text goes only into Jev `state` and Claude user turns; floor price and internal notes never reach Claude; post-check on output |
| Data | Buyer phone numbers stored only with consent ("What's your WhatsApp?"); "stop" deactivates waitlist + follow-ups |
| Egress (optional) | Sprite network policy: allow defaults + `api.sprites.dev` only |

## 11. Repo layout

Conventions follow [coollabsio/orbit](https://github.com/coollabsio/orbit): `AGENTS.md` + `.ai/` handoff guides, a Cargo
workspace with one-way crate dependencies, `docs/specs/`, `.changes/` change files, `deploy/` scripts, `marketing/`.

```
dealbot/
├─ AGENTS.md  CLAUDE.md  README.md  CHANGELOG.md  justfile  Cargo.toml  rust-toolchain.toml  .env.example
├─ .ai/            README · PROJECT_OVERVIEW (P0 checklist) · ARCHITECTURE · DEVELOPMENT · lessons
├─ .changes/       one file per user-visible change (scripts/change.sh)
├─ .github/        CI (fmt, clippy -D warnings, test) · PR template
├─ apps/server/    binary `dealbot`
│  └─ src/  main.rs (startup, router)
│           routes/ telegram.rs · tick.rs · dashboard.rs          (planned)
│           buyer.rs · seller.rs                                   (planned)
│           providers/ jev.rs · claude.rs · pinecone.rs · telegram.rs   (planned, all via the gateway)
│           repositories/ items.rs · buyers.rs · …                (planned, SQL only here)
├─ crates/dealbot/   item.rs (state machine) · money.rs (amounts)  · policy.rs · guard.rs (planned)
├─ crates/platform/  config.rs · database.rs · migrations/
├─ deploy/         sprite-setup.sh · deploy.sh · smoke.sh · README.md
├─ docs/           operations.md · specs/ (PRD, technical design)
├─ marketing/      hackathon/submission.md (form, posts, demo shot list)
└─ scripts/        change.sh · seed.sql
```

## 12. Deploy and operations
```bash
just deploy       # deploy/deploy.sh: git archive HEAD | sprite exec --stdin → cargo build --release → services restart app → smoke
just logs         # tail /.sprite/logs/services/app.log
just checkpoint   # before recording the demo; roll back with sprite restore
```
- DB inspection: `sprite exec -s dealbot -- sqlite3 /home/sprite/dealbot/data/dealbot.sqlite`
- Full ops table: [`docs/operations.md`](../operations.md)

## 13. Testing
- `policy tests` (`cargo test`): table of decision fixtures → expected action, incl. the floor-price rule, reserved/sold overrides, the two-turn waitlist (no loop), and low-confidence escalation. Also covers `parse_offer_amount` (`48k`, `48,000`, `48 hajar`, `5pm` → none) and the reply guard (`"come at 5pm"` passes, the floor price fails). This is the logic that must not regress.
- `scripts/seed.sql` (`just seed`) + a second Telegram account as "buyer" for the end-to-end dry-run.
- Jev question tuning: run 10–15 real past DM threads through `providers/jev.rs` and eyeball the answers; adjust criteria wording.

## 14. Build plan
| # | Step | Est. | Done when |
|---|---|---|---|
| 0 | Accounts, keys, connectors, Playground checks (§4.3) | 0.5h | All four 200 |
| 1 | ~~Repo, axum, schema~~ (done) · Sprite service, Telegram webhook echo via gateway | 1h | Bot echoes from the Sprite URL |
| 1b | `scripts/seed.sql` (`just seed`): shop profile + 10 tone examples (replaces interactive onboarding for the hackathon) | 0.25h | Profile in DB |
| 2 | Seller: listing extraction + caption (one call), preview, commands | 1.5h | `#P001 available` from a photo + text |
| 3 | Buyer pipeline: Jev decide → policy → Claude write → save | 3h | Correct replies + decisions stored |
| 4 | Reservations, backup queue, soft sold, waitlist capture | 2h | Demo steps 2–4 work |
| 5 | Pinecone waitlist + match notify | 2h | Demo step 5 works |
| 6 | `/tick` + follow-ups + dashboard "Run tick" button | 1h | Hold expiry prompt arrives |
| 7 | Dashboard: full state on load + SSE; Jev probability bars, Pinecone scores + Jev confirmation, "zero secrets on the Sprite" + checkpoint note | 1.5h | Live decisions with probabilities |
| 8 | Checkpoint, record, post, submit | 2h | Form submitted |
| — | P1: GitHub cron for `/tick` | +0.25h | — |
| — | P2: interactive onboarding chat (F1) | +1h | — |
| — | P2: Instagram | +3h | — |

## 15. Open technical questions
1. Does the gateway accept SDK requests carrying a dummy API key header? (Playground test)
2. Pinecone connector: control plane only, or index data plane too?
3. Custom API connector: can it place the Telegram token as `/bot<token>/`?
4. Rust: no official SDKs for TypeSafe, Anthropic or Pinecone, so we send the documented JSON with `reqwest`; confirm each request shape in the Gateway Playground.
5. Jev rate limits / latency per request with 9 questions (target < 1 s), and Claude reply latency at low effort; Step 0 benchmark, total < 5 s.
