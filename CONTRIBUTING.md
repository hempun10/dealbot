# Contributing

Thanks for helping. Dealbot is small on purpose: one binary, one SQLite file, one Sprite.

## Before you start

- For anything bigger than a fix, open an issue first so we can agree on the approach.
- Read [`AGENTS.md`](AGENTS.md) and [`.ai/README.md`](.ai/README.md). They are written for AI coding agents, and they are
  the project's rules for everyone: workspace layout, the "Jev decides, writer talks, code enforces" split, the buyer
  safety rules, SQLite conventions.

## Workflow

```bash
just setup
just dev
just check     # web build, lint and tests, API client check, cargo fmt, clippy -D warnings, cargo test
```

- Domain rules (`crates/dealbot`) are plain functions with table tests; a new policy rule gets a row in its table.
- A change a seller or buyer can notice gets a change file: `just change --type fixed --summary '…'`.
- New migration: `just new-migration <name>`. Never edit a migration that has been released.
- Changed a dashboard route or type? Run `just api` and commit the generated client.
- A change to a flow updates its diagram in [`docs/architecture.md`](docs/architecture.md).
- Never commit secrets, `.env*` files (except `.env.example`) or anything under `data/`. Provider keys belong in
  Sprites connectors.

By contributing you agree that your contribution is licensed under the [MIT License](LICENSE).
