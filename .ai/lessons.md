# Lessons

Add one dated line when something surprised you. Newest at the bottom of each section.

## Sprites

- A Sprite pauses ~30 s after the last request; a cold wake restarts processes. In-process timers and background loops
  silently stop. Scheduled work lives in the database and runs in `/tick` (2026-11-28).
- An open browser tab with an SSE stream keeps the Sprite awake (open TCP connection = activity). Good for the demo,
  costs compute otherwise (2026-11-28).
- Connector calls only work from inside a Sprite: the gateway identifies the caller by Fly's request signature, not by a
  token (2026-11-28).
- `sprite url` is deprecated in the CLI (2026-11-03 build): use `sprite config update --url-auth public` and `sprite info` for the URL (2026-11-28).
- The repo is private, so the Sprite cannot `git clone` it. Deploys pipe `git archive HEAD` into `sprite exec --stdin` instead (2026-11-28).

## Jev

- Jev answers Choice, Score and Noul questions only. It cannot pull a number or a name out of text: parse offers in code
  and take free text from Claude's `extracted` output (2026-11-28).

## Matching and replies

- `multilingual-e5-large` puts most similarity scores in a narrow high band; a fixed cut-off like 0.80 drops good matches
  for short mixed-language text. Take Pinecone's top 10 and let a Jev Noul decide (2026-11-28).
- A reply guard that rejects "any number not in the facts" blocks "5pm" and "iPhone 13". Check only money-like amounts
  (`dealbot::money::amounts`) and foreign item codes (2026-11-28).

## Telegram

- Telegram retries webhooks on errors and retries can arrive out of order: dedupe on every `update_id`, not a "last seen"
  number (2026-11-28).
