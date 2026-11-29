# Dealbot

[![CI](https://github.com/hempun10/dealbot/actions/workflows/ci.yml/badge.svg)](https://github.com/hempun10/dealbot/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**A personal sales agent for one-off sellers.** Dealbot answers buyer DMs on Telegram from your live stock, bargains
without ever revealing your lowest price, holds an item for a ready buyer and pings you, says "sorry, it's sold" kindly,
and messages waitlisted buyers first when a similar item arrives. Built for second-hand phones and for Fly.io
**Hacksgiving** (Nov 2026); it runs on one [Fly.io Sprite](https://sprites.dev).

![Seller dashboard: every buyer message with Jev's decision](docs/images/dashboard.png)

## What it does

- **List with one message.** Send the bot a photo and one line ("iPhone 13 128GB, 89% battery, 52k, lowest 48k"); it
  drafts the caption, you reply `post`.
- **Bargains like you would.** Holds the price, counters above your floor, accepts a fair offer. The floor price is
  never sent to the language model.
- **Holds for ready buyers.** A buyer who agrees and names a pickup time gets the item held; you get an alert with
  `sold` / `release` commands. Later buyers join a backup queue.
- **Nobody is ghosted.** When an item sells, waiting buyers get a soft sorry and are asked what they want; Pinecone
  finds them when similar stock arrives, and they hear first.
- **Safe with strangers.** Prompt injection and off-topic chat get one polite line, then silence; floods are cut off;
  group chats are ignored; every reply passes a guard before it is sent.
- **Shows its reasons.** A dashboard (embedded in the binary) lists every decision with Jev's probabilities, plus stock,
  conversations, labels, notes and the waitlist.

## How it works

**Jev decides, the writer talks, code enforces.** [Jev](https://typesafe.ai) (TypeSafe AI) answers questions about the
buyer with probabilities (buyer type, intent, next step, off topic, …). A pure function, `policy::decide`, turns them
into one action and a price. The writer model (OpenAI `gpt-5.4-mini`) only words that action, and `guard::check_reply`
checks the words before anything is sent.

```text
Buyers / seller (Telegram) ──► Sprite: dealbot (Rust, SQLite)
                                   ├─ Jev (TypeSafe AI)  decides: buyer type, intent, next step, follow-up
                                   ├─ OpenAI             writes the reply in the seller's tone
                                   └─ Pinecone           matches the waitlist to new stock
                               all through Sprites connectors: no secrets on the machine
```

Data flow and sequence diagrams for every flow: [`docs/architecture.md`](docs/architecture.md).

## Run your own

You need a Fly.io account with Sprites, a Telegram bot (from [@BotFather](https://t.me/BotFather)), and API keys for
TypeSafe AI, OpenAI and Pinecone. The keys go into **Sprites connectors**, never onto the machine or into the repo.

1. Install the [Sprites CLI](https://sprites.dev), `sprite login`, then from a clone of this repo run
   `deploy/sprite-setup.sh`. It creates the Sprite, the service and a public URL, and deploys
   ([`deploy/README.md`](deploy/README.md)).
2. Create the connectors and the Pinecone index as listed in
   [`docs/operations.md`](docs/operations.md#connectors-fly-dashboard--your-org--connectors), then set their gateway URLs:
   `just sprite-env DEALBOT_TYPESAFE_BASE=… DEALBOT_OPENAI_BASE=… DEALBOT_PINECONE_BASE=…`
3. Connect Telegram: `just telegram-webhook <telegram connector id>`, and
   `just sprite-env DEALBOT_SELLER_TELEGRAM_ID=<your numeric id>`.
4. Edit the shop profile and tone examples in `scripts/seed.sql`, then `just sprite-seed`.
5. `just sprite-tick-token`, `just sprite-dashboard-token`, and `just dashboard` to open the dashboard.

Every setting is a `DEALBOT_*` environment variable: [`docs/operations.md#configuration`](docs/operations.md#configuration).

## Develop

Needs Rust (pinned in `rust-toolchain.toml`), [Bun](https://bun.sh) and [just](https://just.systems).

```bash
just setup
just dev        # server on http://127.0.0.1:3002, dashboard with hot reload on http://127.0.0.1:3003/dashboard/
just check      # what CI runs
```

Without the provider variables the server still starts; connectors only work from inside a Sprite.

## Layout

| Path | Content |
| --- | --- |
| `apps/server` | Axum server and the `dealbot` binary |
| `apps/web` | Seller dashboard (React, embedded in the binary at `/dashboard`) |
| `crates/dealbot` | Domain rules: items, money amounts, decision policy, reply guard |
| `crates/platform` | Configuration, SQLite, migrations |
| `deploy/` | Sprite setup, deploy and smoke scripts |
| `docs/` | [Architecture diagrams](docs/architecture.md), operations guide, `specs/` (PRD, technical design) |
| `.ai/`, `AGENTS.md` | Project guides and rules, written for AI coding agents and humans alike |
| `.changes/`, `CHANGELOG.md` | Change files and the changelog |

## Contributing

Issues and pull requests are welcome: see [`CONTRIBUTING.md`](CONTRIBUTING.md). Security reports:
[`SECURITY.md`](SECURITY.md).

## License

[MIT](LICENSE)
