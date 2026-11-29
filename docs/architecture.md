# How Dealbot works

Diagrams of the code as it runs, for anyone reading or changing it. GitHub renders the Mermaid blocks; edit them in the
same change as the code they describe. The rules behind the flows are in [`AGENTS.md`](../AGENTS.md) and the
[technical design](specs/2026-11-28-technical-design.md).

**The one idea:** Jev decides, the writer model talks, code enforces. Jev (TypeSafe AI) answers questions about the
buyer with probabilities; a pure function (`policy::decide`) turns them into one action and a price; the writer model only
words that action; the reply guard checks the words before anything is sent.

| Diagram | Shows |
| --- | --- |
| [1. System context](#1-system-context) | Who and what Dealbot talks to |
| [2. Inside the Sprite](#2-inside-the-sprite) | Processes, data stores and what data flows where |
| [3. A buyer message](#3-a-buyer-message) | The core pipeline, Jev → policy → writer → guard |
| [4. The seller lists a phone](#4-the-seller-lists-a-phone) | Photo + one line → draft → post → waitlist matching |
| [5. Sold, waitlist, early access](#5-sold-waitlist-early-access) | Backup buyers, the soft sorry, and the match message |
| [6. Item lifecycle](#6-item-lifecycle) | Item states and who may change them |

## 1. System context

Data flow diagram, level 0. Every provider call leaves the Sprite through the Sprites gateway, which adds the credential:
no API key or bot token lives on the Sprite or in the repo.

```mermaid
flowchart LR
    buyer(["Buyer<br/>Telegram app"])
    seller(["Seller<br/>Telegram app + browser"])
    subgraph gwt["Sprites gateway: Telegram connectors"]
        tg["Telegram Bot API<br/>connector: telegram"]
        tgf["Telegram file API<br/>connector: telegram-files"]
    end
    subgraph sprite["Fly.io Sprite"]
        dealbot["Dealbot<br/>one Rust binary + SQLite"]
    end
    subgraph gwa["Sprites gateway: decision, writing, search"]
        jev["TypeSafe Jev<br/>decisions + probabilities"]
        oai["OpenAI gpt-5.4-mini<br/>writes replies, extracts fields"]
        pc["Pinecone<br/>waitlist search"]
    end
    buyer -- "messages" --> tg
    seller -- "listings, commands, answers" --> tg
    tg <-- "webhook in, sendMessage out" --> dealbot
    tgf -- "photo bytes" --> dealbot
    seller -- "dashboard, bearer token" --> dealbot
    dealbot -- "buyer state + questions" --> jev
    dealbot -- "brief, never the floor price" --> oai
    dealbot -- "wants text, phone description" --> pc
```

## 2. Inside the Sprite

Data flow diagram, level 1. The Sprite pauses when idle and can restart at any time, so nothing waits in memory:
scheduled work is a row with a due time, run by `/tick` and at the end of every webhook.

```mermaid
flowchart TB
    tgIn(["Telegram: incoming updates"])
    p1["P1 Webhook<br/>secret header, dedupe,<br/>private chats only"]
    p2["P2 Seller handler<br/>listings, commands,<br/>replies to alerts"]
    p3["P3 Buyer pipeline<br/>flood check, Jev, policy,<br/>writer, guard"]
    p5["P5 Tick<br/>hold ended prompts,<br/>follow-ups, quiet hours"]
    p4["P4 Waitlist matcher<br/>Pinecone recall,<br/>Jev confirms"]
    db[("D1 SQLite<br/>items, buyers, messages,<br/>decisions, waitlist, matches,<br/>escalations, followups")]
    vec[("D2 Pinecone<br/>dealbot-waitlist")]
    tgOut(["Telegram: replies, alerts,<br/>nudges, early access"])
    p6["P6 Dashboard API<br/>state, edits, SSE"]
    browser(["Dashboard in a browser"])

    tgIn --> p1
    p1 -- "seller" --> p2
    p1 -- "buyers" --> p3
    p1 -- "after every update" --> p5
    p2 -- "post" --> p4
    p3 -- "wants" --> vec
    p4 -- "search" --> vec
    p2 & p3 & p4 & p5 <--> db
    p2 & p3 & p4 & p5 --> tgOut
    db <--> p6
    p6 <-- "bearer token, live changes" --> browser
```

The floor price is stored in `items.floor_price` and read only by the policy and the reply guard. It never goes to Jev,
the writer model, the buyer or the dashboard's buyer-facing text.

## 3. A buyer message

The core pipeline (`apps/server/src/buyer.rs`). Every step that changes data happens before the reply is written, so
the reply always matches what happened.

```mermaid
sequenceDiagram
    autonumber
    actor B as Buyer
    participant T as Telegram
    participant W as Webhook
    participant P as Buyer pipeline
    participant D as SQLite
    participant J as Jev
    participant R as policy::decide
    participant O as Writer model
    participant G as Reply guard
    actor S as Seller

    B->>T: "45 ma dinus na dai"
    T->>W: POST /webhook/telegram (secret header)
    W->>D: INSERT processed_updates ON CONFLICT DO NOTHING
    Note over W: duplicate or group chat: stop here, 200
    W->>P: handle(message)
    P->>D: upsert buyer, cancel pending nudge, store message
    alt more than 15 messages in 10 minutes
        P-->>S: one alert, then no replies and no model calls
    end
    P->>D: last quote, counters, off-topic streak, stock
    P->>J: item public facts + last 12 messages, all questions in one request
    J-->>P: next action, intent, walk away, final offer, off topic, mood, tone, ...
    P->>R: answers + situation (offer parsed by code, floor)
    R-->>P: one action, e.g. counter_offer at Rs 49,500
    alt ignore (3rd off-topic message in a row)
        P->>D: store decision, send nothing
    else any other action
        opt reserve
            P->>D: UPDATE items SET status = 'reserved' WHERE status = 'available'
        end
        P->>O: brief: action, price, allowed prices, public facts, conversation
        O-->>P: reply + extracted name, time, budget, wants
        P->>G: prices, item codes, script, length
        alt guard rejects
            P->>O: same brief + what was wrong (one retry)
        end
        Note over P: still no valid reply: "Let me check with the owner"
        P->>T: sendMessage
        T-->>B: reply
        P->>D: store reply, decision with Jev answers, follow-up row
        opt hand-off, unknown fact, deal or new hold
            P-->>S: alert, reply to it to answer the buyer
        end
    end
    W->>W: tick::run, then SSE "changed" to open dashboards
```

Jev questions and their criteria: `questions()` in `buyer.rs`. Thresholds and rules: the constants block and table
tests in `crates/dealbot/src/policy.rs`. Guard: `crates/dealbot/src/guard.rs`.

## 4. The seller lists a phone

`apps/server/src/seller.rs` and `apps/server/src/waitlist.rs`.

```mermaid
sequenceDiagram
    autonumber
    actor S as Seller
    participant W as Webhook
    participant H as Seller handler
    participant O as Writer model
    participant D as SQLite
    participant V as Pinecone
    participant J as Jev
    actor B as Waiting buyer

    S->>W: photo + "iPhone 13 128GB 89% 52k lowest 48k"
    W->>H: sender is DEALBOT_SELLER_TELEGRAM_ID
    alt a reply to an alert
        H->>B: relay the seller's answer
    else a command (post, sold, release, price, list, tick)
        H->>D: run it (status changes through can_move_to)
    else a listing
        H->>O: description, listing schema
        O-->>H: model, storage, battery, price, floor, caption
        H->>H: check_listing: prices must be ones the seller wrote, caption without the floor
        H->>D: replace the draft (one transaction), photo file_id
        H-->>S: preview with the caption, "post" or "discard"
    end
    S->>W: post
    H->>D: draft to available
    H->>V: search active entries, budget at least 95% of the price
    V-->>H: similar wants (score at least 0.6)
    H->>J: one yes/no question per candidate
    J-->>H: yes probabilities
    H->>D: matches rows
    H-->>B: early access message if Jev says yes at least 70% (after quiet hours if late)
    H-->>S: posted, N buyers told
```

## 5. Sold, waitlist, early access

```mermaid
sequenceDiagram
    autonumber
    actor A as Buyer A
    actor B as Buyer B
    participant P as Bot
    participant D as SQLite
    participant V as Pinecone
    actor S as Seller

    A->>P: "5 baje aauchu, 49k final"
    P->>D: reserve P001 for A, hold for shop.hold_hours
    P-->>S: 🔥 A is ready, held for 3 h
    B->>P: "iPhone 13 cha?"
    P->>D: backup_queue (B)
    P-->>B: someone is checking it out, you are first in line
    S->>P: "sold P001"
    P->>D: reserved to sold (seller only)
    P-->>B: soft sorry + "budget and storage?" (or a followups row until quiet hours end)
    B->>P: "50k samma, 128GB"
    P->>D: Jev states_wants, policy save_waitlist, waitlist row
    P->>V: upsert wants text + budget
    P-->>B: you are on the list
    S->>P: lists and posts a similar phone
    P->>V: search, then Jev confirms B
    P-->>B: early access before anyone else
```

If the seller sends `release P001` instead, the item goes back to available and the first buyer in the backup queue
gets "it is free again". When a hold runs out, `/tick` asks the seller "did they come?" once; it never releases or sells
by itself.

## 6. Item lifecycle

`ItemStatus::can_move_to` in `crates/dealbot/src/item.rs`. Status updates use
`UPDATE … WHERE id = ? AND status = ?`, so a second writer loses cleanly instead of overwriting.

```mermaid
stateDiagram-v2
    [*] --> Draft: seller sends photo + description
    Draft --> Available: seller "post"
    Draft --> [*]: seller "discard" or a new description
    Available --> Reserved: agent, buyer agreed and ready
    Reserved --> Available: seller "release"
    Available --> Sold: seller "sold"
    Reserved --> Sold: seller "sold"
    Sold --> [*]
    note right of Reserved
        hold_until = now + hold hours
        tick asks the seller once when it ends
    end note
```

## Where to look

| Part | File |
| --- | --- |
| Routes, app state, `openapi` command | `apps/server/src/main.rs` |
| Telegram webhook and client | `apps/server/src/telegram.rs` |
| Buyer pipeline, Jev questions, writer instructions | `apps/server/src/buyer.rs` |
| Seller chat and commands | `apps/server/src/seller.rs`, `crates/dealbot/src/command.rs` |
| Decision policy and its table tests | `crates/dealbot/src/policy.rs` |
| Reply guard | `crates/dealbot/src/guard.rs` |
| Offer parsing | `crates/dealbot/src/money.rs` |
| Waitlist and matching | `apps/server/src/waitlist.rs` |
| Scheduled work | `apps/server/src/tick.rs`, `crates/dealbot/src/clock.rs` |
| Dashboard API | `apps/server/src/dashboard.rs` |
| Dashboard UI | `apps/web` ([UI conventions](../.ai/UI_CONVENTIONS.md)) |
| Schema | `crates/platform/migrations` |
