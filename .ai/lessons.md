# Lessons

Add one dated line when something surprised you. Newest at the bottom of each section.

## Sprites

- Scheduled work runs on `POST /tick`, on the seller's `tick` command and after every webhook; each row is claimed with a guarded UPDATE before it is acted on, so overlapping runs never double-send (2026-11-28).

- A Sprite pauses ~30 s after the last request; a cold wake restarts processes. In-process timers and background loops
  silently stop. Scheduled work lives in the database and runs in `/tick` (2026-11-28).
- An open browser tab with an SSE stream keeps the Sprite awake (open TCP connection = activity). Good for the demo,
  costs compute otherwise (2026-11-28).
- Connector calls only work from inside a Sprite: the gateway identifies the caller by Fly's request signature, not by a
  token (2026-11-28).
- `sprite url` is deprecated in the CLI (2026-11-03 build): use `sprite config update --url-auth public` and `sprite info` for the URL (2026-11-28).
- The repo was private, so the Sprite could not `git clone` it. Deploys pipe `git archive HEAD` into `sprite exec --stdin` instead (2026-11-28).

## Jev

- Jev answers Choice, Score and Noul questions only. It cannot pull a number or a name out of text: parse offers in code
  and take free text from Claude's `extracted` output (2026-11-28).

## Matching and replies

- The Pinecone connector proxies the data plane too: `<gateway>/indexes/<index name>/records/...` reaches the index host, so no second connector is needed. Upsert is NDJSON (`application/x-ndjson`), header `X-Pinecone-API-Version: 2025-04` (2026-11-28).
- Jev match wording matters: "would this buyer want this phone?" gave 0.59 for an iPhone 12/13 128GB wish vs a 13 Pro 256GB within budget. Saying that the same or a better model (newer, Pro, more storage) within budget counts, and another brand or a lower model does not, gave 0.95, with Samsung, 14 Pro Max-only and over-budget wishes all ≤ 0.18 (2026-11-28).
- Pinecone e5 scored a Samsung S22 wish 0.82 against an iPhone 13 Pro: similarity only finds candidates, Jev decides (2026-11-28).
- Jev checks many waitlist candidates in one request: one Noul question per candidate, keyed `wl_<id>`, all candidates in `state` (2026-11-28).

- gpt-4.1-mini (switched for speed) writes noticeably rougher romanized Nepali than gpt-5.4-mini, invented "a new iPhone is coming soon" once, and turns took 4.1–5.7 s vs 4.5–6.8 s, so the speed gain is small (2026-11-28).
- The writer said "I'm holding it for you" on a plain accepted offer. An accepted offer from a ready buyer now becomes a real hold (`policy::READY`), and accept_offer is told not to claim a hold (2026-11-28).

- The writer sometimes accepts the buyer's number when told to counter (the buyer's own amount passes the floor check). The guard now requires every price action's reply to state that price (2026-11-28).
- gpt-5.4-mini slips single Devanagari words into romanized Nepali replies even when told not to; the guard rejects them and the retry is clean (+~2 s) (2026-11-28).
- Buyers drop the "k" ("45 ma dinus"): `money::offer_for` reads bare numbers as thousands near the item's price (2026-11-28).
- Jev with 13 buyer questions: ~0.6 s from the Sprite; one buyer turn end to end 4.5–6.8 s (2026-11-28).

- Writer benchmark from the Sprite, Responses API with a strict JSON schema, mixed Nepali-English buyer: gpt-4.1-mini 1.6 s,
  gpt-5.4-mini 2.2 s, gpt-6.2-sol 3.0 s, gpt-5.5 3.4 s; all wrote usable replies and extracted the pickup time. Chosen:
  gpt-5.4-mini. Jev with 2 questions: 0.3 s (2026-11-28).

- `multilingual-e5-large` puts most similarity scores in a narrow high band; a fixed cut-off like 0.80 drops good matches
  for short mixed-language text. Take Pinecone's top 10 and let a Jev Noul decide (2026-11-28).
- A reply guard that rejects "any number not in the facts" blocks "5pm" and "iPhone 13". Check only money-like amounts
  (`dealbot::money::amounts`) and foreign item codes (2026-11-28).

## Dashboard

- SQLite drops the JSON subtype when a `json_object`/`json_group_array` result passes through a scalar subquery, so the
  outer `json_object` embeds it as a string. Wrap each subquery in `json(...)` (2026-11-29).
- Axum 0.8: `/dashboard/{*path}` does not match `/dashboard/`; that path needs its own route (2026-11-29).
- Jev score answers run from 0 to the last criterion (5 criteria: 0–4), with `legend` and `probabilities` keyed by index;
  Noul answers are only `{ type, noul }` (2026-11-29).

## Telegram

- There is no Telegram connector: use a Custom API connector with base URL `https://api.telegram.org`, `auth_method: url_path` and `auth_url_path_template: /bot{token}`. Never put the token in the base URL: that field is returned in plain text by the Sprites API (2026-11-28).
- `sprite exec --stdin` with a body from a script is fragile; upload request bodies with `sprite exec --file local:/tmp/x.json` and `curl -d @/tmp/x.json` (2026-11-28).
- A connector with an empty access policy answers 403 "no access policy configured"; Telegram answering `404 Not Found` means the URL is not `/bot<token>/<method>` (2026-11-28).

- Telegram retries webhooks on errors and retries can arrive out of order: dedupe on every `update_id`, not a "last seen"
  number (2026-11-28).
- 2026-11-28: `sprite-env services` cannot change a service's env after create; runtime values go in `~/dealbot/.env` (dotenvy, service dir `~/dealbot`), edited with `just sprite-env`.
- 2026-11-28: Telegram photo downloads (`/file/bot<token>/…`) can't go through the Custom API connector (its template puts `/bot{token}` first), so listings are extracted from the caption text; photos are kept as `file_id`s and re-sent by id.
- 2026-11-29: Photo downloads do work through a **second** Custom API connector with base URL `https://api.telegram.org/file` (same `/bot{token}` template): `getFile` on the main connector, then GET `<files gateway>/<file_path>`. Telegram answers `application/octet-stream`, so the dashboard sets `image/jpeg` itself.
- 2026-11-29: To keep the writer from re-listing specs on an off-topic steer-back, leave the item facts out of the brief (code) rather than asking in the prompt: gpt-5.4-mini ignored "don't repeat specs" until the facts were gone. One quoted example line in the action text made replies short and consistent.
- 2026-11-29: Connector calls only work from the Sprite, so prompt changes are tested with a second binary on the Sprite (own `CARGO_TARGET_DIR`, port 8099, a `.backup` copy of the DB, fake seller id so no alerts reach the real seller) fed synthetic webhook updates.
- 2026-11-29: gpt-5.4-mini slips Devanagari words into romanized Nepali often enough to break 1 in 3 runs, and a retry that names the problem repeats it. OpenAI strict `json_schema` honours a string `pattern` (a negated class over U+0900 to U+097F, written with the literal characters): constrained decoding makes the slip impossible, so set it whenever the buyer or seller writes in Latin letters.
- 2026-11-29: Run demo or test traffic against a second binary with `DEALBOT_TELEGRAM_BASE` pointed at a local stub that logs `sendMessage`/`sendPhoto` and forwards only `getFile`: every outgoing message is captured, none reaches a real chat. The demo process runs the same binary path as the live one; find it by `DEALBOT_DATABASE_PATH` in `/proc/<pid>/environ`, never by name.
