-- Undo 0014_kitchen_full (dev/test convenience; data in new columns is lost).

DROP TABLE IF EXISTS kds_devices;

DROP INDEX IF EXISTS kitchen_queue_station_created_idx;
DROP INDEX IF EXISTS kitchen_queue_line_live_uq;

ALTER TABLE kitchen_queue
    DROP COLUMN IF EXISTS line_id,
    DROP COLUMN IF EXISTS name_snapshot,
    DROP COLUMN IF EXISTS quantity,
    DROP COLUMN IF EXISTS ready_at;

DELETE FROM kitchen_queue WHERE status = 'recalled';

ALTER TABLE kitchen_queue DROP CONSTRAINT IF EXISTS kitchen_queue_status_check;
ALTER TABLE kitchen_queue
    ADD CONSTRAINT kitchen_queue_status_check
    CHECK (status IN ('queued', 'fired', 'completed'));
