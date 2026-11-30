-- P2.1: catalog core — bilingual names, archived, availability, item tax,
-- kitchen stations. Additive only: M1 columns and data stay untouched.

ALTER TABLE categories
    ADD COLUMN name_ar TEXT,
    ADD COLUMN name_fr TEXT,
    ADD COLUMN position INTEGER NOT NULL DEFAULT 0,
    ADD COLUMN archived BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN updated_at TIMESTAMPTZ NOT NULL DEFAULT now();

CREATE TABLE stations (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
    branch_id UUID NOT NULL REFERENCES branches(id),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    name_ar TEXT,
    name_fr TEXT,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, branch_id, name)
);

ALTER TABLE items
    ADD COLUMN name_ar TEXT,
    ADD COLUMN name_fr TEXT,
    ADD COLUMN archived BOOLEAN NOT NULL DEFAULT FALSE,
    ADD COLUMN available BOOLEAN NOT NULL DEFAULT TRUE,
    ADD COLUMN tax_rate_bps INTEGER NOT NULL DEFAULT 0
        CHECK (tax_rate_bps BETWEEN 0 AND 10000),
    ADD COLUMN station_id UUID REFERENCES stations(id),
    ADD COLUMN updated_at TIMESTAMPTZ NOT NULL DEFAULT now();

CREATE INDEX items_tenant_branch_active_idx
    ON items (tenant_id, branch_id) WHERE archived = FALSE;
CREATE INDEX categories_tenant_branch_idx
    ON categories (tenant_id, branch_id) WHERE archived = FALSE;
