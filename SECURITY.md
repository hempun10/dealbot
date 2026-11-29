# Security

Please do not open a public issue for a vulnerability. Report it privately through GitHub:
**Security → Report a vulnerability** on this repository. Include what you found, how to reproduce it, and what an
attacker could do with it.

Areas that matter most:

- Anything that leaks a seller's floor price, internal notes or another buyer's data to a buyer.
- Ways around the webhook secret, the tick token or the dashboard token.
- Prompt injection that makes the bot act outside the buyer safety rules in [`AGENTS.md`](AGENTS.md).

Dealbot keeps no provider credentials: keys live in Sprites connectors. If you find a key or token in this repository,
report it the same way.
