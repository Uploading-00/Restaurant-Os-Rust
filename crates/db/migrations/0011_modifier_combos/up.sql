-- P2.2: modifiers and combos. Additive only — no existing column or row
-- is touched. Bilingual names mirror the P2.1 catalog convention
-- (`name` required, `name_ar`/`name_fr` optional).

CREATE TABLE modifier_groups (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
    branch_id UUID NOT NULL REFERENCES branches(id),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    name_ar TEXT,
    name_fr TEXT,
    min_select INTEGER NOT NULL DEFAULT 0 CHECK (min_select >= 0),
    max_select INTEGER CHECK (max_select IS NULL OR max_select >= 1),
    position INTEGER NOT NULL DEFAULT 0,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, branch_id, name),
    CHECK (max_select IS NULL OR max_select >= min_select)
);

CREATE TABLE modifier_options (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
    branch_id UUID NOT NULL REFERENCES branches(id),
    group_id UUID NOT NULL REFERENCES modifier_groups(id) ON DELETE CASCADE,
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    name_ar TEXT,
    name_fr TEXT,
    price_delta_cents BIGINT NOT NULL DEFAULT 0 CHECK (price_delta_cents >= 0),
    position INTEGER NOT NULL DEFAULT 0,
    available BOOLEAN NOT NULL DEFAULT TRUE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, branch_id, group_id, name)
);

-- Which modifier groups a POS item offers, in display order. Both sides are
-- tenant/branch scoped, so the link table carries no tenant columns of its own.
CREATE TABLE item_modifier_groups (
    item_id UUID NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    group_id UUID NOT NULL REFERENCES modifier_groups(id) ON DELETE CASCADE,
    position INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (item_id, group_id)
);

CREATE TABLE combos (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
    branch_id UUID NOT NULL REFERENCES branches(id),
    name TEXT NOT NULL CHECK (length(trim(name)) > 0),
    name_ar TEXT,
    name_fr TEXT,
    price_cents BIGINT NOT NULL CHECK (price_cents >= 0),
    tax_rate_bps INTEGER NOT NULL DEFAULT 0
        CHECK (tax_rate_bps BETWEEN 0 AND 10000),
    available BOOLEAN NOT NULL DEFAULT TRUE,
    archived BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, branch_id, name)
);

CREATE TABLE combo_items (
    combo_id UUID NOT NULL REFERENCES combos(id) ON DELETE CASCADE,
    item_id UUID NOT NULL REFERENCES items(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    position INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (combo_id, item_id)
);

CREATE INDEX modifier_groups_tenant_branch_idx
    ON modifier_groups (tenant_id, branch_id) WHERE archived = FALSE;
CREATE INDEX modifier_options_group_idx
    ON modifier_options (group_id) WHERE archived = FALSE;
CREATE INDEX combos_tenant_branch_idx
    ON combos (tenant_id, branch_id) WHERE archived = FALSE;
