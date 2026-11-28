# Hacksgiving submission

Form: https://docs.google.com/forms/d/e/1FAIpQLSfZ_xearoDOSRXI3VjAbM4BJlObUdxSFO0SDwyZ8G6M2lapRQ/viewform
Deadline: **Sun 29 Nov 2026, 11:59 PM PT** (Mon 30 Nov, 1:44 PM NPT). Fill the links when they exist.

## Form answers

| Field | Answer |
| --- | --- |
| Agent name | Dealbot |
| What does your agent do? | A personal sales agent for thrift sellers: it answers buyer DMs from live stock, reserves phones so nothing is double-sold, says "sorry, it's sold" kindly, and messages waitlisted buyers the moment a similar phone arrives. Every decision is a Jev probability; when it isn't sure, it asks the seller. |
| Sprites connectors | TypeSafe AI (Jev), Anthropic (Claude), Pinecone, Custom API (Telegram) |
| Link to your code | _TODO: GitHub URL_ |
| Link to your demo | _TODO: video URL_ |
| Link to your post | _TODO: X / LinkedIn URL tagging @flydotio_ |
| Anything else | Runs on one Sprite with zero provider secrets on it: every call goes through the Sprites gateway. Rust binary, SQLite on the Sprite disk, wakes on Telegram webhooks. |

## Social post drafts

**X / Bluesky (short):**

> I sell thrift phones. 50 DMs a day, half about phones that already sold.
> So I built Dealbot on @flydotio Sprites: it answers from live stock, reserves for serious buyers, says "sorry, it's
> sold" nicely, and pings waitlisted buyers when a similar phone lands.
> Jev decides, Claude talks, Pinecone matches. #Hacksgiving
> [video]

**LinkedIn (longer):**

> Every phone in a thrift shop is one of a kind. That breaks every DM bot I tried: they don't know what "sold" means,
> and they forget the people who asked.
>
> For Fly.io's #Hacksgiving I built Dealbot, a personal sales agent that runs on a Sprite:
> • answers buyers from my live stock, in my tone
> • reserves a phone for a ready buyer and keeps a backup queue
> • turns "sorry, it's sold" into a waitlist entry, and messages those buyers first when a similar phone arrives
> • reads each buyer (researcher, bargainer, ready to buy) with TypeSafe's Jev, and asks me when it isn't sure
>
> Stack: Rust, SQLite, Sprites connectors for TypeSafe AI, Anthropic and Pinecone; no secrets on the machine.
> [video] @flydotio

## Demo video (~90 s)

Follow the PRD demo script (§11). Shot list:

1. 0:00 Hook: phone screen full of "available?" DMs (5 s).
2. 0:05 Seller sends a photo + one line → preview → "post" (10 s).
3. 0:15 Buyer A: battery question, bargain held, "I'll take it at 5" → seller gets the 🔥 alert; dashboard shows the
   Jev bars moving from researcher to ready buyer (25 s).
4. 0:40 Buyer B asks → "someone's checking it out" → backup queue (10 s).
5. 0:50 Seller: "P042 sold" → Buyer B gets the soft reply → gives a budget → waitlist (15 s).
6. 1:05 Seller lists a similar phone → Buyer B's phone buzzes with early access; dashboard shows the Pinecone score and
   Jev's yes (15 s).
7. 1:20 Close: "zero secrets on the Sprite", connectors list, repo link (10 s).
