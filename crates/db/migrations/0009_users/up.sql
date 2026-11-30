ALTER TABLE users ADD COLUMN IF NOT EXISTS is_active BOOLEAN NOT NULL DEFAULT TRUE;
ALTER TABLE users ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ NOT NULL DEFAULT now();

CREATE TABLE IF NOT EXISTS user_roles (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    role_key TEXT NOT NULL,
    PRIMARY KEY (user_id, role_key)
);

-- Backfill existing single-role users
INSERT INTO user_roles (user_id, role_key)
SELECT id, role FROM users
ON CONFLICT DO NOTHING;
