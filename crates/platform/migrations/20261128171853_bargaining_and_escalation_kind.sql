-- Price the shop quoted in each decision (counter-offer, accepted offer), and what each seller alert is about.
ALTER TABLE decisions ADD COLUMN price_quoted INTEGER;
ALTER TABLE escalations ADD COLUMN kind TEXT NOT NULL DEFAULT 'question' CHECK (kind IN ('question', 'handoff', 'deal'));
