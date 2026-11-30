-- P3.1: additive order metadata for idempotent POS creation and list/detail reads.
ALTER TABLE orders
    ADD COLUMN IF NOT EXISTS idempotency_key TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS orders_tenant_branch_idempotency_uq
    ON orders (tenant_id, branch_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;
