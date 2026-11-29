# Architecture

Details and rationale: [`docs/specs/2026-11-28-technical-design.md`](../docs/specs/2026-11-28-technical-design.md).
This file is the map; the spec is the territory. Diagrams of every flow (DFD, sequences, item states):
[`docs/architecture.md`](../docs/architecture.md).

## Crates

| Crate | Owns | Must not depend on |
| --- | --- | --- |
| `crates/dealbot` | `item` (state machine), `money` (amount parser), `policy` (Jev answers → action), `guard` (reply check) | Axum, SQLx, Tokio, reqwest |
| `crates/platform` | `Config` (`DEALBOT_*`), `database::open` (WAL, busy timeout, foreign keys, migrations), `migrations/` | Axum, provider clients |
| `apps/server` | Router, routes, repositories (SQL), providers (Jev, writer, Pinecone, Telegram), dashboard API + embedded web app, binary `dealbot` | — |
| `apps/web` | Dashboard UI (React). Talks only to `/api/*` through the generated client (`src/api/generated`) | Server code |

`main.rs` is the startup boundary: read config, open the database (runs migrations), bind, serve, shut down on
SIGTERM (the Sprite runtime stops services with it) or Ctrl-C.

## Buyer message flow

```text
webhook → dedupe (processed_updates) → buyer + message rows → takeover? → resolve item
  → parse_offer_amount → Jev (all questions, one call) → policy (pure) → side effects (DB transaction)
  → writer { reply, extracted } → guard → persist extracted → Telegram send → decision row + SSE event
```

No network call happens inside a database transaction. Scheduled work (hold expiry, follow-ups, digest) is rows with a
due time, processed by `POST /tick`, because the Sprite pauses when idle.

## Persistence

- One SQLite file (`DEALBOT_DATABASE_PATH`) on the Sprite's persistent disk. WAL, `busy_timeout = 5 s`, foreign keys on.
- Schema: `crates/platform/migrations/`, embedded in the binary and applied at startup.
- Invariants in the schema: item status `CHECK`, reserved items need `reserved_by` and `hold_until`,
  `floor_price <= price`, one shop row, unique buyer per channel.

## Security

- No provider credentials on the Sprite: the Sprites gateway attaches them (deny-by-default access policy, name prefix
  `dealbot`).
- Public URL: Telegram secret header, tick bearer token, dashboard token. `/health/*` is open and reveals nothing.
- Buyer text goes only into Jev `state` and the writer's input. The floor price never reaches the writer; the guard checks
  every reply.
