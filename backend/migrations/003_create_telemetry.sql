DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_available_extensions WHERE name = 'timescaledb') THEN
        CREATE EXTENSION IF NOT EXISTS timescaledb;
    END IF;
END $$;

CREATE TABLE IF NOT EXISTS sensor_readings (
    reading_id       UUID NOT NULL DEFAULT gen_random_uuid(),
    device_id        TEXT NOT NULL REFERENCES devices(device_id) ON DELETE CASCADE,
    sensor_id        TEXT NOT NULL,
    boot_id          TEXT NOT NULL,
    sequence         BIGINT NOT NULL,
    recorded_at      TIMESTAMPTZ NOT NULL,
    raw_value        INTEGER NOT NULL,
    processed_value  DOUBLE PRECISION,
    unit             TEXT NOT NULL,
    sensor_status    TEXT NOT NULL,
    firmware_version TEXT NOT NULL,
    is_valid         BOOLEAN NOT NULL DEFAULT TRUE,
    ingested_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (reading_id, recorded_at)
);

-- Upgrade to TimescaleDB hypertable + 90-day retention automatically when available;
-- falls back cleanly to standard indexed PostgreSQL on free hosts like Neon.
DO $$
BEGIN
    IF EXISTS (SELECT 1 FROM pg_extension WHERE extname = 'timescaledb') THEN
        PERFORM create_hypertable('sensor_readings', 'recorded_at', if_not_exists => TRUE);
        PERFORM add_retention_policy('sensor_readings', INTERVAL '90 days', if_not_exists => TRUE);
    END IF;
END $$;

CREATE UNIQUE INDEX IF NOT EXISTS uq_sensor_readings_dedup
    ON sensor_readings (device_id, boot_id, sequence, recorded_at);

CREATE INDEX IF NOT EXISTS idx_sensor_readings_device_time
    ON sensor_readings (device_id, recorded_at DESC);
