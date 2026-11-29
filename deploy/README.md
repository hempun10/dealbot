# Deploy to a Fly.io Sprite

Dealbot runs as one service on one Sprite. The Sprite builds the binary itself (8 vCPUs) with the toolchain pinned in
`rust-toolchain.toml`. Provider credentials never touch the Sprite: they live in Fly connectors
([`docs/operations.md`](../docs/operations.md#connectors-fly-dashboard--your-org--connectors)).

## First time

1. Install the Sprites CLI and sign in: `curl -fsSL https://sprites.dev/install.sh | sh`, `sprite login`.
2. Commit, then run from the repo root:

   ```bash
   deploy/sprite-setup.sh
   ```

   It creates the Sprite `dealbot` (`SPRITE=…` for another name), installs the pinned Rust toolchain, creates the
   service `app` (starts at boot, restarts on crash, wakes on HTTP), makes the URL public, then deploys.
3. Add the connectors and set their gateway URLs on the service (see `docs/operations.md`), then `just deploy`.

Deploys stream the committed `HEAD` with `git archive | sprite exec --stdin`, so the Sprite needs no GitHub credentials
(this also works for private forks). Layout on the Sprite: `~/dealbot/app` (source, replaced each deploy), `~/dealbot/target` (build
cache), `~/dealbot/data` (SQLite, kept).

> Check the CLI flags once with `sprite --help` / `sprite exec --help` if a command is refused.

## Every change after that

```bash
just deploy    # committed HEAD → cargo build --release on the Sprite → restart → smoke test
```

Migrations run at startup, so a deploy needs no separate migration step.

## Before a risky change

```bash
just checkpoint                       # snapshot the whole Sprite
sprite restore -s dealbot <checkpoint>   # roll back if it breaks something
```
