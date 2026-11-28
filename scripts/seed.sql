-- Demo shop profile. Idempotent: run again after editing. Replace the tone examples with ~10 of your real replies.
INSERT INTO shop (id, name, location, payment, warranty, tone_examples, bargain_pct, hold_hours)
VALUES (
    1,
    'Phone Thrift',
    'Kathmandu (pickup) · delivery inside the valley',
    'Cash, eSewa, Khalti',
    '7-day check warranty, no returns after that',
    json_array(
        'Hajur available cha 👍 89% battery, no issues',
        'Last price 50k, cover free dinchu',
        'Sorry dai, yo chai bikyo 😅 similar aayo bhane message garchu',
        'Aaja 5 baje aauna milcha? Location pathaidinchu',
        'Original ho, box ra charger sanga'
    ),
    8,
    3
)
ON CONFLICT (id) DO UPDATE SET
    name = excluded.name,
    location = excluded.location,
    payment = excluded.payment,
    warranty = excluded.warranty,
    tone_examples = excluded.tone_examples,
    bargain_pct = excluded.bargain_pct,
    hold_hours = excluded.hold_hours;
