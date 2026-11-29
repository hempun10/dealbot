# Development

## Requirements

- Rust from `rust-toolchain.toml` (rustup installs it on first use)
- [just](https://just.systems) (`brew install just`)
- [Bun](https://bun.sh) for the dashboard (`curl -fsSL https://bun.sh/install | bash`)
- `sqlite3` for inspecting the database
- The Sprites CLI for deploys: `curl -fsSL https://sprites.dev/install.sh | sh`, then `sprite login`

## Setup and local run

```bash
just setup
cp .env.example .env.local     # optional: just loads it
just dev                       # server http://127.0.0.1:3002, dashboard http://127.0.0.1:3003/dashboard/#token=<DEALBOT_DASHBOARD_TOKEN>
just seed                      # shop profile + tone examples (after the first start created the database)
```

Local runs use `data/dealbot.sqlite`. `just db-reset` deletes it (development only).

Provider calls only work **from the Sprite** (the gateway identifies the calling Sprite). Locally, test domain logic
with `just test` and HTTP routes with curl; test provider calls on the Sprite.

## Commands

| Command | What it does |
| --- | --- |
| `just dev` | Server on 127.0.0.1:3002 + dashboard dev server on 127.0.0.1:3003 (proxies `/api`) |
| `just web-build` | Build `apps/web/dist` (the server embeds it; rebuild the server after) |
| `just api` | Regenerate the dashboard's typed client from the server's OpenAPI description |
| `just test` | `cargo test --workspace` + `bun test` |
| `just check` | Web build, oxlint, web tests, `api-check`, `cargo fmt --check`, Clippy `-D warnings`, tests (run before handing work back) |
| `just new-migration <name>` | New `crates/platform/migrations/<UTC timestamp>_<name>.sql` |
| `just seed` | Apply `scripts/seed.sql` to the local database |
| `just change …` | Write a change file (`scripts/change.sh`) |
| `just deploy` | Ship committed HEAD to the Sprite, build, restart the service, smoke test |
| `just logs` | Follow the service log on the Sprite |
| `just dashboard` | Open the Sprite's dashboard signed in |
| `just checkpoint` | Snapshot the Sprite (do this before recording the demo) |

## Deploy

First time: [`deploy/README.md`](../deploy/README.md). After that: `just deploy`.
