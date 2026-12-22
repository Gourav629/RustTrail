CREATE TABLE IF NOT EXISTS device_alerts (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    device_id   TEXT NOT NULL REFERENCES devices(device_id) ON DELETE CASCADE,
    boot_id     TEXT,
    alert_type  TEXT NOT NULL,
    detail      TEXT NOT NULL,
    severity    TEXT NOT NULL DEFAULT 'warning' CHECK (severity IN ('info', 'warning', 'critical')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_device_alerts_device_time
    ON device_alerts (device_id, created_at DESC);

CREATE TABLE IF NOT EXISTS device_commands (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    device_id        TEXT NOT NULL REFERENCES devices(device_id) ON DELETE CASCADE,
    issued_by        UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    command_type     TEXT NOT NULL,
    payload          JSONB NOT NULL,
    status           TEXT NOT NULL DEFAULT 'published' CHECK (status IN ('published', 'failed')),
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_device_commands_device_time
    ON device_commands (device_id, created_at DESC);
