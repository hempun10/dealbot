# Operations

## Configuration

Dealbot reads configuration only from `DEALBOT_*` environment variables (on the Sprite: the service's `--env`
plus `~/dealbot/.env`, which the binary loads at start, is not in git and survives deploys; locally: `.env.local`,
loaded by `just`). None of them is a provider credential: credentials live in Fly connectors.

| Variable | Default | Status | Meaning |
| --- | --- | --- | --- |
| `DEALBOT_LISTEN` | `127.0.0.1:3002` | used | Address to bind. On the Sprite: `0.0.0.0:8080` |
| `DEALBOT_DATABASE_PATH` | `data/dealbot.sqlite` | used | SQLite file |
| `DEALBOT_TYPESAFE_BASE` | — | used | Gateway URL of the TypeSafe connector |
| `DEALBOT_OPENAI_BASE` | — | used | Gateway URL of the OpenAI connector (writer model) |
| `DEALBOT_PINECONE_BASE` | — | used | Gateway URL of the Pinecone connector. The index `dealbot-waitlist` (integrated `multilingual-e5-large`, field `wants_text`, aws us-east-1) is reached at `<base>/indexes/dealbot-waitlist/…` |
| `DEALBOT_TELEGRAM_BASE` | — | used | Gateway URL of the Telegram Custom API connector |
| `DEALBOT_TELEGRAM_FILE_BASE` | — | optional | Gateway URL of the "telegram-files" connector. Lets the dashboard show listing photos; without it they show a placeholder |
| `DEALBOT_SELLER_TELEGRAM_ID` | — | used | Seller's numeric Telegram user id (the step 1 echo bot replies with yours) |
| `DEALBOT_TELEGRAM_WEBHOOK_SECRET` | — | used | 16–256 chars `A-Za-z0-9_-`; Telegram sends it in `X-Telegram-Bot-Api-Secret-Token`. Set both Telegram variables or neither |
| `DEALBOT_TICK_TOKEN` | — | used | Bearer token for `POST /tick` (16+ chars). Created on the Sprite by `just sprite-tick-token`; `just tick` runs it |
| `DEALBOT_DASHBOARD_TOKEN` | — | used | Bearer token for the dashboard API (`/api/*`, 16+ chars). Created on the Sprite by `just sprite-dashboard-token`; `just dashboard` opens the dashboard signed in |
| `RUST_LOG` | `info` | used | Log filter |

## Connectors (Fly dashboard → your org → Connectors)

| Connector | Credential | Access policy |
| --- | --- | --- |
| TypeSafe AI | Your TypeSafe API key | Name prefix `dealbot` |
| OpenAI | Your OpenAI API key (writer model `gpt-5.4-mini`; Anthropic can replace it later) | Name prefix `dealbot` |
| Pinecone | Your Pinecone API key | Name prefix `dealbot` |
| Custom API "telegram" | Base URL `https://api.telegram.org`, auth method URL path, template `/bot{token}` | Name prefix `dealbot` |
| Custom API "telegram-files" (optional, id `Byz5z4ruPeLmzNo4W_mrNw`) | Base URL `https://api.telegram.org/file`, same bot token, auth method URL path, template `/bot{token}` | Name prefix `dealbot` |

Test each one in the connector's **Gateway Playground** before writing code against it. Copy the gateway URL from the
connector page into the matching `DEALBOT_*_BASE` variable.

## On the Sprite

| Task | Command |
| --- | --- |
| Telegram webhook (sets base + secret in `~/dealbot/.env`, registers the webhook) | `just telegram-webhook` |
| Set a value in `~/dealbot/.env` and restart | `just sprite-env DEALBOT_SELLER_TELEGRAM_ID=123` |
| Seed the shop profile on the Sprite | `just sprite-seed` |
| Dashboard token (once) | `just sprite-dashboard-token` |
| Open the dashboard signed in | `just dashboard` (`<url>/dashboard/#token=…`; the token stays in that browser) |
| Service log | `just logs` (`/.sprite/logs/services/app.log`) |
| Service state | `sprite exec -s dealbot -- sprite-env services get app` |
| Database | `sprite exec -s dealbot -- sqlite3 /home/sprite/dealbot/data/dealbot.sqlite` |
| Snapshot | `just checkpoint` |
| Roll back | `sprite restore -s dealbot <checkpoint>` |
| URL and auth | `sprite info -s dealbot` |
