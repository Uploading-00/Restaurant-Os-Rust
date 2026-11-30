-- P3.2: additive order operation states and reasons.
ALTER TABLE orders DROP CONSTRAINT IF EXISTS orders_status_check;
ALTER TABLE orders
    ADD CONSTRAINT orders_status_check
    CHECK (status IN (
        'draft', 'submitted', 'preparing', 'ready', 'paid',
        'voided', 'refunded', 'completed'
    ));

ALTER TABLE orders
    ADD COLUMN IF NOT EXISTS void_reason TEXT,
    ADD COLUMN IF NOT EXISTS refund_reason TEXT,
    ADD COLUMN IF NOT EXISTS completed_at TIMESTAMPTZ;
