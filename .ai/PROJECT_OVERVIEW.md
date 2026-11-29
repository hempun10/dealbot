# Project overview

## Product

Dealbot answers buyer DMs for a seller of one-off items (thrift phones first). It replies from live stock in the
seller's tone, reserves items so nothing is double-sold, says "sorry, it's sold" kindly, keeps a waitlist, and
messages waitlisted buyers when a similar item arrives. Every judgement about a buyer is a Jev decision with
probabilities and confidence; low confidence goes to the seller instead of guessing.

The seller manages everything from a private Telegram chat with the agent. Buyers use Telegram for the hackathon
(Instagram and WhatsApp later).

## Hackathon rules it must meet

- Runs on a Fly.io **Sprite**, uses at least one **Sprites connector** (we use TypeSafe AI, OpenAI, Pinecone and a
  Custom API connector for Telegram).
- Built during Nov 23–29. Submission: code link, demo link, social post tagging @flydotio
  ([`marketing/hackathon/submission.md`](../marketing/hackathon/submission.md)).

## P0 checklist (build log)

Tick an item when it works on the Sprite, not only locally.

- [x] Workspace, SQLite + initial schema, health routes
- [x] Step 0: connectors tested from the Sprite (Telegram getMe, Jev 0.3 s, OpenAI gpt-5.4-mini 2.2 s)
- [x] Step 1: Sprite service, public URL, Telegram webhook echo through the gateway
- [x] Step 1b: `just seed` shop profile + tone examples
- [x] Step 2: seller listing (photos + text → fields + caption in one writer call), commands
- [x] Step 3: buyer pipeline (Jev → policy → writer → guard → send), decisions stored; Jev-guided bargaining, mood and reply tone
- [x] Step 4: reservations, backup queue, soft sold reply, two-turn waitlist capture
- [x] Step 5: Pinecone waitlist + Jev confirmation + match messages
- [x] Step 6: `/tick` (hold expiry, follow-ups) + dashboard "Run tick" button
- [x] Step 7: dashboard (Linear-style tables + sheets, live SSE, Jev bars, labels/notes, stock edit, settings, photos via telegram-files connector)
- [ ] Step 8: checkpoint, demo video, social post, form

## Runtime shape

```text
Telegram (buyers, seller)
  -> https://dealbot-<org>.sprites.app   (Sprite, public URL)
    -> dealbot binary (Sprite service, port 8080)
      -> /webhook/telegram, /tick, /dashboard, /health/*
      -> SQLite file on the Sprite disk (WAL)
      -> Sprites gateway -> TypeSafe (Jev), OpenAI (writer), Pinecone, Telegram
```
