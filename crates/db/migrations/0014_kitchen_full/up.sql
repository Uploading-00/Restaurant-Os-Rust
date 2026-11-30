-- P4.1: line-level kitchen tickets, KDS device registry and ready recall.
-- All changes are additive; the legacy order-level queue rows keep working.

ALTER TABLE kitchen_queue DROP CONSTRAINT IF EXISTS kitchen_queue_status_check;
ALTER TABLE kitchen_queue
    ADD CONSTRAINT kitchen_queue_status_check
    CHECK (status IN ('queued', 'fired', 'completed', 'recalled'));

ALTER TABLE kitchen_queue
    ADD COLUMN IF NOT EXISTS line_id UUID,
    ADD COLUMN IF NOT EXISTS name_snapshot TEXT,
    ADD COLUMN IF NOT EXISTS quantity INT,
    ADD COLUMN IF NOT EXISTS ready_at TIMESTAMPTZ;

-- One live ticket per order line (partial: completed tickets never conflict).
CREATE UNIQUE INDEX IF NOT EXISTS kitchen_queue_line_live_uq
    ON kitchen_queue (order_id, line_id)
    WHERE line_id IS NOT NULL AND status <> 'completed';

-- Per-order position inside a station so bump/recall stay deterministic.
CREATE INDEX IF NOT EXISTS kitchen_queue_station_created_idx
    ON kitchen_queue (tenant_id, branch_id, station, created_at);

CREATE TABLE IF NOT EXISTS kds_devices (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
    branch_id UUID NOT NULL REFERENCES branches(id),
    name TEXT NOT NULL,
    stations TEXT[] NOT NULL DEFAULT '{}',
    fullscreen BOOLEAN NOT NULL DEFAULT false,
    sound_enabled BOOLEAN NOT NULL DEFAULT true,
    last_seen_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE UNIQUE INDEX IF NOT EXISTS kds_devices_tenant_branch_name_uq
    ON kds_devices (tenant_id, branch_id, name);
