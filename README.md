# Dealbot

**A personal sales agent for one-off sellers.** Dealbot answers buyer DMs from your live stock, reserves items so
nothing is double-sold, says "sorry, it's sold" kindly, and messages waitlisted buyers the moment a similar item
arrives. Built for Fly.io **Hacksgiving**; runs on one Sprite.

```text
Buyers / seller (Telegram) ──► Sprite: dealbot (Rust, SQLite)
                                   ├─ Jev (TypeSafe AI)  decides: buyer type, intent, next step, follow-up
                                   ├─ OpenAI (gpt-5.4-mini) writes the reply in the seller's tone
                                   └─ Pinecone           matches the waitlist to new stock
                               all through Sprites connectors: no secrets on the machine
```

How it works, with data flow and sequence diagrams: [`docs/architecture.md`](docs/architecture.md).

## Quick start

```bash
just setup
just dev        # http://127.0.0.1:3002/health/ready
just check
```

Deploy: [`deploy/README.md`](deploy/README.md).

## Layout

| Path | Content |
| --- | --- |
| `apps/server` | Axum server and the `dealbot` binary |
| `apps/web` | Seller dashboard (React, embedded in the binary at `/dashboard`) |
| `crates/dealbot` | Domain rules: items, money amounts, decision policy, reply guard |
| `crates/platform` | Configuration, SQLite, migrations |
| `deploy/` | Sprite setup, deploy and smoke scripts |
| `docs/` | [Architecture diagrams](docs/architecture.md), operations guide, `specs/` (PRD, technical design) |
| `marketing/` | Hackathon submission, post drafts, demo script |
| `.ai/`, `AGENTS.md` | Guides and rules for AI agents working on this repo |
| `.changes/`, `CHANGELOG.md` | Change files and the changelog |
