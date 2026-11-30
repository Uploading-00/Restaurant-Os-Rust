DROP INDEX IF EXISTS categories_tenant_branch_idx;
DROP INDEX IF EXISTS items_tenant_branch_active_idx;

ALTER TABLE items
    DROP COLUMN IF EXISTS updated_at,
    DROP COLUMN IF EXISTS station_id,
    DROP COLUMN IF EXISTS tax_rate_bps,
    DROP COLUMN IF EXISTS available,
    DROP COLUMN IF EXISTS archived,
    DROP COLUMN IF EXISTS name_fr,
    DROP COLUMN IF EXISTS name_ar;

DROP TABLE IF EXISTS stations;

ALTER TABLE categories
    DROP COLUMN IF EXISTS updated_at,
    DROP COLUMN IF EXISTS archived,
    DROP COLUMN IF EXISTS position,
    DROP COLUMN IF EXISTS name_fr,
    DROP COLUMN IF EXISTS name_ar;
