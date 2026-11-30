ALTER TABLE orders
    DROP COLUMN IF EXISTS void_reason,
    DROP COLUMN IF EXISTS refund_reason,
    DROP COLUMN IF EXISTS completed_at;

ALTER TABLE orders DROP CONSTRAINT IF EXISTS orders_status_check;
ALTER TABLE orders
    ADD CONSTRAINT orders_status_check
    CHECK (status IN ('draft', 'submitted', 'preparing', 'ready', 'paid'));
