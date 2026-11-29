# Dealbot AI handoff

Fast start for a new maintainer and their AI agent. Read in order before changing code:

1. [`PROJECT_OVERVIEW.md`](./PROJECT_OVERVIEW.md): product, current state, P0 checklist.
2. [`ARCHITECTURE.md`](./ARCHITECTURE.md): crates, request flow, persistence, security. Diagrams:
   [`docs/architecture.md`](../docs/architecture.md).
3. [`DEVELOPMENT.md`](./DEVELOPMENT.md): setup, commands, checks, deploy.
4. [`UI_CONVENTIONS.md`](./UI_CONVENTIONS.md): dashboard look and code style.
5. [`lessons.md`](./lessons.md): mistakes and surprises already met.

Specs (the source of truth for behaviour):

- [`docs/specs/2026-11-28-prd.md`](../docs/specs/2026-11-28-prd.md): flows, requirements, guardrails, demo script.
- [`docs/specs/2026-11-28-technical-design.md`](../docs/specs/2026-11-28-technical-design.md): pipeline, Jev questions,
  policy table, providers, schema, scheduler.

## Current status in one paragraph

The P0 pipeline runs on the Sprite: seller listing over Telegram, buyer replies (Jev → policy → writer → guard),
bargaining, reservations, backup queue, waitlist with Pinecone + Jev matching, and `/tick` for holds and follow-ups.
The dashboard (`apps/web`, served at `/dashboard`) shows the full state with live updates. Left: step 8 (checkpoint,
demo video, post, submission). See the checklist in `PROJECT_OVERVIEW.md`.

## First commands

```bash
just setup     # bun install, dashboard build, cargo build
just dev       # server :3002 + dashboard :3003/dashboard/
just check     # web build/lint/tests, api-check, fmt, clippy, tests
```
