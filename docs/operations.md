# Operations

## Configuration

Dealbot reads configuration only from `DEALBOT_*` environment variables (on the Sprite: the service's `--env`; locally:
`.env.local`, loaded by `just`). None of them is a provider credential: credentials live in Fly connectors.

| Variable | Default | Status | Meaning |
| --- | --- | --- | --- |
| `DEALBOT_LISTEN` | `127.0.0.1:3002` | used | Address to bind. On the Sprite: `0.0.0.0:8080` |
| `DEALBOT_DATABASE_PATH` | `data/dealbot.sqlite` | used | SQLite file |
| `DEALBOT_TYPESAFE_BASE` | — | step 3 | Gateway URL of the TypeSafe connector |
| `DEALBOT_OPENAI_BASE` | — | step 2 | Gateway URL of the OpenAI connector (writer model) |
| `DEALBOT_PINECONE_BASE` | — | step 5 | Gateway URL of the Pinecone connector (index host, see the spec §7.3) |
| `DEALBOT_TELEGRAM_BASE` | — | step 1 | Gateway URL of the Telegram Custom API connector |
| `DEALBOT_SELLER_TELEGRAM_ID` | — | step 1 | Seller's numeric Telegram user id |
| `DEALBOT_TELEGRAM_WEBHOOK_SECRET` | — | step 1 | Random string; Telegram sends it in `X-Telegram-Bot-Api-Secret-Token` |
| `DEALBOT_TICK_TOKEN` | — | step 6 | Bearer token for `POST /tick` |
| `DEALBOT_DASHBOARD_TOKEN` | — | step 7 | Token for `/dashboard` |
| `RUST_LOG` | `info` | used | Log filter |

## Connectors (Fly dashboard → your org → Connectors)

| Connector | Credential | Access policy |
| --- | --- | --- |
| TypeSafe AI | Your TypeSafe API key | Name prefix `dealbot` |
| OpenAI | Your OpenAI API key (writer model `gpt-5.4-mini`; Anthropic can replace it later) | Name prefix `dealbot` |
| Pinecone | Your Pinecone API key | Name prefix `dealbot` |
| Custom API "telegram" | Base URL `https://api.telegram.org`, auth method URL path, template `/bot{token}` | Name prefix `dealbot` |

Test each one in the connector's **Gateway Playground** before writing code against it. Copy the gateway URL from the
connector page into the matching `DEALBOT_*_BASE` variable.

## On the Sprite

| Task | Command |
| --- | --- |
| Service log | `just logs` (`/.sprite/logs/services/app.log`) |
| Service state | `sprite exec -s dealbot -- sprite-env services get app` |
| Database | `sprite exec -s dealbot -- sqlite3 /home/sprite/dealbot/data/dealbot.sqlite` |
| Snapshot | `just checkpoint` |
| Roll back | `sprite restore -s dealbot <checkpoint>` |
| URL and auth | `sprite info -s dealbot` |
