CREATE TABLE IF NOT EXISTS devices (
    device_id        TEXT PRIMARY KEY,
    owner_user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name             TEXT NOT NULL,
    sensor_id        TEXT NOT NULL DEFAULT 'hw827_001',
    firmware_version TEXT,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS idx_devices_owner ON devices(owner_user_id);

CREATE TABLE IF NOT EXISTS device_credentials (
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    device_id     TEXT NOT NULL REFERENCES devices(device_id) ON DELETE CASCADE,
    mqtt_username TEXT NOT NULL UNIQUE,
    status        TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'revoked')),
    rotated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS device_status (
    device_id       TEXT PRIMARY KEY REFERENCES devices(device_id) ON DELETE CASCADE,
    online          BOOLEAN NOT NULL DEFAULT FALSE,
    state           TEXT NOT NULL DEFAULT 'offline',
    sensor_status   TEXT NOT NULL DEFAULT 'unknown',
    boot_id         TEXT,
    rssi_dbm        SMALLINT,
    free_heap_bytes BIGINT,
    last_sequence   BIGINT,
    last_seen_at    TIMESTAMPTZ,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
