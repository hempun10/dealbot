-- Initial schema (docs/specs/2026-11-28-technical-design.md §8).
-- Times are unix seconds (INTEGER). JSON is stored as TEXT. Flags are 0/1 INTEGER.

CREATE TABLE shop (
    id             INTEGER PRIMARY KEY CHECK (id = 1),
    name           TEXT    NOT NULL,
    location       TEXT,
    payment        TEXT,
    warranty       TEXT,
    tone_examples  TEXT    NOT NULL DEFAULT '[]',
    bargain_pct    REAL    NOT NULL DEFAULT 8,
    bargain_abs    INTEGER,
    hold_hours     INTEGER NOT NULL DEFAULT 3,
    auto_mode      INTEGER NOT NULL DEFAULT 0 CHECK (auto_mode IN (0, 1)),
    auto_threshold REAL    NOT NULL DEFAULT 3.0,
    quiet_start    TEXT    NOT NULL DEFAULT '22:00',
    quiet_end      TEXT    NOT NULL DEFAULT '08:00',
    timezone       TEXT    NOT NULL DEFAULT 'Asia/Kathmandu'
);

CREATE TABLE buyers (
    id                            INTEGER PRIMARY KEY,
    channel                       TEXT    NOT NULL CHECK (channel IN ('telegram', 'instagram', 'whatsapp')),
    channel_user_id               TEXT    NOT NULL,
    name                          TEXT,
    phone                         TEXT,
    language                      TEXT,
    style                         TEXT    NOT NULL DEFAULT '{}',
    type                          TEXT,
    seriousness                   REAL,
    wants_text                    TEXT,
    paused_until                  INTEGER,
    awaiting_waitlist_for_item_id INTEGER REFERENCES items (id),
    created_at                    INTEGER NOT NULL DEFAULT (unixepoch()),
    last_message_at               INTEGER,
    UNIQUE (channel, channel_user_id)
);

CREATE TABLE items (
    id               INTEGER PRIMARY KEY,
    code             TEXT    NOT NULL UNIQUE,
    model            TEXT    NOT NULL,
    brand            TEXT,
    storage          TEXT,
    battery          TEXT,
    condition        TEXT,
    defects          TEXT    NOT NULL DEFAULT '[]',
    price            INTEGER NOT NULL CHECK (price > 0),
    floor_price      INTEGER CHECK (floor_price IS NULL OR floor_price <= price),
    photos           TEXT    NOT NULL DEFAULT '[]',
    caption          TEXT,
    status           TEXT    NOT NULL DEFAULT 'draft' CHECK (status IN ('draft', 'available', 'reserved', 'sold')),
    reserved_by      INTEGER REFERENCES buyers (id),
    hold_until       INTEGER,
    hold_prompted_at INTEGER,
    reservation      TEXT,
    extra_facts      TEXT    NOT NULL DEFAULT '{}',
    sold_at          INTEGER,
    created_at       INTEGER NOT NULL DEFAULT (unixepoch()),
    CHECK (status <> 'reserved' OR (reserved_by IS NOT NULL AND hold_until IS NOT NULL))
);

CREATE TABLE messages (
    id         INTEGER PRIMARY KEY,
    buyer_id   INTEGER NOT NULL REFERENCES buyers (id),
    item_id    INTEGER REFERENCES items (id),
    direction  TEXT    NOT NULL CHECK (direction IN ('in', 'out')),
    text       TEXT    NOT NULL,
    raw        TEXT,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX messages_buyer ON messages (buyer_id, id);

CREATE TABLE decisions (
    id                 INTEGER PRIMARY KEY,
    buyer_id           INTEGER NOT NULL REFERENCES buyers (id),
    item_id            INTEGER REFERENCES items (id),
    message_id         INTEGER REFERENCES messages (id),
    answers            TEXT    NOT NULL,
    action             TEXT    NOT NULL,
    confidence         REAL,
    approved_by_seller INTEGER CHECK (approved_by_seller IN (0, 1)),
    created_at         INTEGER NOT NULL DEFAULT (unixepoch())
);
CREATE INDEX decisions_buyer ON decisions (buyer_id, id);

CREATE TABLE backup_queue (
    item_id     INTEGER NOT NULL REFERENCES items (id),
    buyer_id    INTEGER NOT NULL REFERENCES buyers (id),
    position    INTEGER NOT NULL,
    notified_at INTEGER,
    PRIMARY KEY (item_id, buyer_id)
);

CREATE TABLE waitlist (
    id          INTEGER PRIMARY KEY,
    buyer_id    INTEGER NOT NULL REFERENCES buyers (id),
    wants_text  TEXT    NOT NULL,
    max_budget  INTEGER,
    pinecone_id TEXT,
    active      INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
    created_at  INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE TABLE matches (
    waitlist_id INTEGER NOT NULL REFERENCES waitlist (id),
    item_id     INTEGER NOT NULL REFERENCES items (id),
    score       REAL,
    jev_yes     REAL,
    notified_at INTEGER,
    PRIMARY KEY (waitlist_id, item_id)
);

CREATE TABLE followups (
    id       INTEGER PRIMARY KEY,
    buyer_id INTEGER NOT NULL REFERENCES buyers (id),
    item_id  INTEGER REFERENCES items (id),
    due_at   INTEGER NOT NULL,
    kind     TEXT    NOT NULL,
    status   TEXT    NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'sent', 'cancelled')),
    attempt  INTEGER NOT NULL DEFAULT 1 CHECK (attempt BETWEEN 1 AND 2)
);
CREATE INDEX followups_due ON followups (status, due_at);

CREATE TABLE approvals (
    id                  INTEGER PRIMARY KEY,
    buyer_id            INTEGER NOT NULL REFERENCES buyers (id),
    decision_id         INTEGER REFERENCES decisions (id),
    proposed_action     TEXT    NOT NULL,
    proposed_text       TEXT,
    status              TEXT    NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'approved', 'edited', 'skipped')),
    telegram_message_id INTEGER,
    created_at          INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE TABLE escalations (
    id                  INTEGER PRIMARY KEY,
    buyer_id            INTEGER NOT NULL REFERENCES buyers (id),
    item_id             INTEGER REFERENCES items (id),
    question            TEXT    NOT NULL,
    telegram_message_id INTEGER,
    answer              TEXT,
    status              TEXT    NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'answered')),
    created_at          INTEGER NOT NULL DEFAULT (unixepoch())
);

CREATE TABLE processed_updates (
    update_id  INTEGER PRIMARY KEY,
    created_at INTEGER NOT NULL DEFAULT (unixepoch())
);
