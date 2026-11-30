DROP INDEX IF EXISTS orders_tenant_branch_idempotency_uq;
ALTER TABLE orders DROP COLUMN IF EXISTS idempotency_key;
