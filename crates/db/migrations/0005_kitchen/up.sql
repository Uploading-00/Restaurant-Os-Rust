CREATE TABLE kitchen_queue (
    id UUID PRIMARY KEY,
    tenant_id UUID NOT NULL REFERENCES restaurants(id) ON DELETE CASCADE,
    branch_id UUID NOT NULL REFERENCES branches(id),
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    station TEXT NOT NULL DEFAULT 'main',
    status TEXT NOT NULL DEFAULT 'queued'
        CHECK (status IN ('queued', 'fired', 'completed')),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    fired_at TIMESTAMPTZ,
    completed_at TIMESTAMPTZ
);

CREATE INDEX kitchen_queue_order_idx ON kitchen_queue (order_id);
