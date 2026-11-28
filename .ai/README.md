# Dealbot AI handoff

Fast start for a new maintainer and their AI agent. Read in order before changing code:

1. [`PROJECT_OVERVIEW.md`](./PROJECT_OVERVIEW.md): product, current state, P0 checklist.
2. [`ARCHITECTURE.md`](./ARCHITECTURE.md): crates, request flow, persistence, security.
3. [`DEVELOPMENT.md`](./DEVELOPMENT.md): setup, commands, checks, deploy.
4. [`lessons.md`](./lessons.md): mistakes and surprises already met.

Specs (the source of truth for behaviour):

- [`docs/specs/2026-11-28-prd.md`](../docs/specs/2026-11-28-prd.md): flows, requirements, guardrails, demo script.
- [`docs/specs/2026-11-28-technical-design.md`](../docs/specs/2026-11-28-technical-design.md): pipeline, Jev questions,
  policy table, providers, schema, scheduler.

## Current status in one paragraph

Workspace skeleton: the `dealbot` binary starts, opens SQLite (WAL, busy timeout, foreign keys), runs the initial
migration (all tables of the technical design §8) and serves `/health/live` and `/health/ready`. The domain crate has the
item state machine and the money-amount parser with tests. No provider, webhook or dashboard code yet: next is build
step 1 (Telegram webhook through the Sprites gateway).

## First commands

```bash
just setup     # toolchain + first build
just dev       # http://127.0.0.1:3002/health/ready
just check     # fmt, clippy, tests
```
