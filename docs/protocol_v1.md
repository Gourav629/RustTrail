# HW-827 IoT Protocol Specification (v1)

Shared contract across ESP32 Rust firmware (`firmware/`), Rust Axum backend (`backend/`), and Flutter app (`mobile/`).

## MQTT Topics (QoS 1, TLS port 8883)
- `hw827/v1/devices/{device_id}/telemetry` — device → backend
- `hw827/v1/devices/{device_id}/status` — device → backend (retained + LWT `"offline"`)
- `hw827/v1/devices/{device_id}/alerts` — device → backend
- `hw827/v1/devices/{device_id}/commands` — backend → device

## Telemetry JSON
```json
{
  "schema_version": 1,
  "device_id": "esp32_001",
  "sensor_id": "hw827_001",
  "boot_id": "fa77a24a-78c23d25-a7982a83-f0011bf8",
  "sequence": 102,
  "timestamp": "2026-12-22T05:20:00Z",
  "raw_value": 1800,
  "processed_value": 72.5,
  "unit": "bpm",
  "sensor_status": "active",
  "firmware_version": "0.3.0"
}
```
`sensor_status` values: `warming_up`, `active`, `no_signal`, `motion_artifact`, `fault_rail_low`, `fault_rail_high`, `fault_flatline`, `fault_out_of_range`.

## Status JSON (retained / LWT)
```json
{
  "schema_version": 1,
  "device_id": "esp32_001",
  "boot_id": "fa77a24a-78c23d25-a7982a83-f0011bf8",
  "state": "online",
  "rssi_dbm": -34,
  "free_heap_bytes": 177972,
  "timestamp": "2026-12-22T05:20:00Z"
}
```

## Alert JSON
```json
{
  "schema_version": 1,
  "device_id": "esp32_001",
  "boot_id": "fa77a24a-78c23d25-a7982a83-f0011bf8",
  "alert_type": "fault_flatline",
  "detail": "Sensor fault detected on HW-827 ADC1",
  "timestamp": "2026-12-22T05:20:00Z"
}
```

## Remote Commands (strictly allow-listed on backend & ESP32)
- `{"command":"request_reading"}`
- `{"command":"request_diagnostics"}`
- `{"command":"set_interval","interval_ms":2000}` (`500..=60000`)
- `{"command":"restart"}`

## REST API (`https://YOUR_DOMAIN`)
- `GET /health`
- `POST /api/v1/auth/register` | `login` | `refresh` | `logout`
- `GET /api/v1/devices` | `POST /api/v1/devices`
- `GET /api/v1/devices/{device_id}` | `/status`
- `GET /api/v1/devices/{device_id}/telemetry?start=&end=&limit=&offset=&bucket=raw|hour|day`
- `GET /api/v1/devices/{device_id}/telemetry/latest`
- `GET /api/v1/devices/{device_id}/alerts?limit=`
- `POST /api/v1/devices/{device_id}/commands`

## WebSocket (`wss://YOUR_DOMAIN/ws/devices/{device_id}`)
Authenticate via `Authorization: Bearer <jwt>` or `?token=<jwt>` (WSS only in production).
Broadcast envelope:
```json
{ "type": "telemetry|status|alert", "device_id": "esp32_001", "data": { } }
```
