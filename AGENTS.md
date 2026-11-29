# Dealbot agent instructions

Read [`.ai/README.md`](.ai/README.md) first: it lists the project guides in order.

Dealbot is a personal sales agent for one-off sellers (thrift phones first), built for Fly.io **Hacksgiving**.
Deadline: **Sun 29 Nov 2026, 11:59 PM PT** (Mon 30 Nov, 1:44 PM NPT). Until the demo flow in
[`docs/specs/2026-11-28-prd.md`](docs/specs/2026-11-28-prd.md) §11 works end to end, build only P0 requirements.
Do not start P1/P2 work, refactors or "nice to have" changes unless the user asks.

## Workspace

One Cargo workspace, one-way dependencies:

- `crates/dealbot`: domain rules (item state machine, money amounts, decision policy, reply guard). It does not
  depend on Axum, SQLx, Tokio or any HTTP client. Every rule is a plain function with plain tests.
- `crates/platform`: configuration, SQLite setup, migrations.
- `apps/server`: Axum routes, SQL repositories, provider clients (Jev, Claude, Pinecone, Telegram), the `dealbot` binary.
- `apps/web`: the seller dashboard (React 19, Vite, Tailwind 4, shadcn base-nova, TanStack Query; Bun workspace). The
  server embeds `apps/web/dist` at compile time and serves it at `/dashboard`. Its API client in `src/api/generated` is
  generated from the server's utoipa description: after changing a dashboard route or type, run `just api` and commit
  the result; never edit generated files. UI rules: [`.ai/UI_CONVENTIONS.md`](.ai/UI_CONVENTIONS.md).

Dealbot reads configuration only from `DEALBOT_*` environment variables. A new variable goes into
`crates/platform/src/config.rs`, [`docs/operations.md#configuration`](docs/operations.md#configuration) and `.env.example`
in the same change.

## Decisions: Jev decides, Claude talks, code enforces

- **Jev** (TypeSafe AI, `POST /v1/systemone`) answers every judgement about a buyer: Choice, Score and Noul questions,
  all in one request. Do not ask the writer model for a classification that a Jev question can answer (except in the documented
  fallback when Jev is unavailable).
- Jev returns only choices, scores and probabilities. It **cannot extract** numbers or text. Offers come from
  `dealbot::money::parse_offer_amount`; names, budgets and wants come from the writer's `extracted` output.
- **The policy** (`crates/dealbot/src/policy.rs`) turns Jev's answers into one action. It is a pure function. Thresholds
  live in one constants block there. Every new rule gets a row in its table test.
- **The writer model** only writes the reply (and extracts fields). It never decides whether to reserve, sell or escalate.
  For the hackathon it is OpenAI `gpt-5.4-mini` through the OpenAI connector (no Anthropic key yet); Claude can replace
  it later by swapping `providers/writer.rs`.

## Buyer safety rules

These are product requirements, not style. A change that weakens one needs the user's explicit approval.

1. Never send the floor price, internal notes or another item's code to the writer model, and run the reply guard
   (`dealbot::guard`) on every outgoing reply.
2. Answer only from stored item facts. Unknown fact → "let me check" + an `escalations` row for the seller.
3. Only the seller publishes, releases or sells an item (`ItemStatus::can_move_to` with `Actor::Seller`).
4. Max 2 follow-ups per buyer per item. "stop" turns off waitlist and follow-ups at once.
5. No outgoing message to a buyer between quiet hours (`shop.quiet_start` to `quiet_end`), except replies to them.
6. If asked whether it is a bot, the agent says it is the shop's assistant.
7. Only phones and the deal. Jev's `off_topic` question → one `steer_back` line (no seller alert, no full specs in the
   writer brief); after `OFF_TOPIC_REPLIES` in a row, no reply. More than `FLOOD_MESSAGES` in `FLOOD_WINDOW_SECS` → no
   replies and no model calls, one seller alert. Group chats are ignored. Replies over `guard::MAX_REPLY_CHARS` are blocked.

## Connectors and secrets

- Every provider call goes through the **Sprites gateway** (`https://api.sprites.dev/v1/gateway/<provider>/<conn>/<path>`).
  The gateway adds the credential. Never put an API key in code, the repo, `.env.example` or a Sprite env var.
  The only documented exception is the Telegram fallback in the technical design §5.4.
- Base URLs come from `DEALBOT_*_BASE` variables. Do not send an `Authorization` header to the gateway.
- There is no official TypeSafe, OpenAI or Pinecone SDK for Rust: use `reqwest` with serde types for the request and
  response shapes we use, and keep each provider in one file under `apps/server/src/providers/`.
- Writer: model constant in `providers/writer.rs` (`gpt-5.4-mini`, Responses API `POST /v1/responses`, `reasoning.effort: low` only for gpt-5 models, strict `json_schema` output `{ reply, extracted }`). Check `status == "completed"` before reading the output.

## SQLite

- Use runtime queries (`sqlx::query`, `query_as`, `query_scalar`) with `?` placeholders. Do not use the compile-time
  macros (`query!`): they need a database at build time.
- Times are unix seconds (`INTEGER`). JSON is `TEXT`. Flags are 0/1 `INTEGER`: bind `i64`.
- Put invariants in the schema (`CHECK`, `UNIQUE`, foreign keys) rather than only in Rust.
- Multi-row changes run in one transaction (`pool.begin()`). **No network call inside a transaction**: call Jev,
  Claude, Pinecone or Telegram before it starts or after it commits. Keep transactions short.
- Item status changes: check `can_move_to`, then `UPDATE items SET status = ? … WHERE id = ? AND status = ?` and treat
  0 rows changed as "someone else got there first".
- Migrations: `just new-migration <name>`. Never edit or rename a migration that has been applied anywhere.

## Sprite runtime

- A Sprite pauses after ~30 s without traffic and can cold-boot (processes restart). **No in-process timers or
  background loops for scheduled work**: write a row with a due time and process it in `POST /tick`.
- The Telegram webhook processes the update fully, then returns 200. Deduplicate with
  `INSERT INTO processed_updates … ON CONFLICT DO NOTHING` first.
- The Sprite URL is public. Every route except `/health/*` checks a secret (Telegram secret header, tick token,
  dashboard token).

## Tests and checks

- `just test` runs `cargo test --workspace` and the web tests (`bun test`, seconds). Run it after every change.
- Before you hand work back, run `just check` (web build + oxlint + tests, `just api-check`, `cargo fmt --check`,
  Clippy with `-D warnings`, tests). Fix new warnings.
- Domain rules get table tests in their own module. Do not add test frameworks.
- Local dev: `just dev` runs the server on `127.0.0.1:3002` and the dashboard dev server on `127.0.0.1:3003/dashboard/`. Use ports 3002+ only (4000s and 5174 are taken on this machine).

## Change files

Each change that the seller or a buyer can notice gets a file in `.changes/`, in the same commit:

```bash
scripts/change.sh --type added --summary 'Soft sold reply that offers the waitlist' --detail 'The buyer gives budget and storage in their next message'
scripts/change.sh --notes   # entries of the next release
```

- Types: `added`, `changed`, `deprecated`, `removed`, `fixed`, `security`, `maintenance`.
- The summary reads as one sentence after its heading (`Added …`, `Fixed …`), names the thing, not the file, and ends
  without a period. `Fixed` describes the bug, not the fix. A `--detail` says how it works now.
- Tests, docs, refactors and tooling need no file.

## Diagrams

[`docs/architecture.md`](docs/architecture.md) holds Mermaid diagrams of every flow. A change to a flow (a new step,
action, connector or item state) updates its diagram in the same commit.

## Lessons

When you hit something non-obvious (a gateway quirk, a Jev wording that works better, a Sprite behaviour), add one
dated line to [`.ai/lessons.md`](.ai/lessons.md) in the same task.

## Git

Do not commit or push unless the user asks. Never commit `.env.local` or anything under `data/`.
