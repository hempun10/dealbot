-- Seller's own labels (JSON array of short strings, e.g. ["prospect"]) and notes on a buyer, edited on the dashboard.
ALTER TABLE buyers ADD COLUMN labels TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(labels) AND json_type(labels) = 'array');
ALTER TABLE buyers ADD COLUMN notes TEXT;
