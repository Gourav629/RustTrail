# Phase 3: EMQX Cloud Setup & Verification

Never commit real MQTT passwords, CA private keys, or admin credentials to Git.

## 1. Create Deployment
1. Sign in at <https://cloud.emqx.com/> and create a **Serverless** deployment (free tier).
2. Note the **Broker Address** (e.g. `xxxxxxxx.ala.asia-southeast1.emqxsl.com`) and **MQTT over TLS Port** (`8883`).
3. Under **Overview**, download the **Server CA Certificate** (`emqxsl-ca.crt`) and save it locally as `e:\Antigravity\hw827-iot\certs\emqxsl-ca.crt` (already gitignored by `*.crt`).

## 2. Create Separate MQTT Credentials (Access Control → Authentication)
Create **two distinct accounts** (never share, never expose EMQX admin creds to ESP32 or Flutter):

| Identity | Username | Password | Client ID |
| --- | --- | --- | --- |
| ESP32 device | `esp32_001` | strong random password | `esp32_001` |
| Rust Axum backend | `hw827_backend` | different strong random password | `hw827_backend` |

## 3. Configure Topic-Level Permissions (Access Control → Authorization)
Use **Deny by default** (explicit allow rules only):

| Username | Action | Topic | Permission |
| --- | --- | --- | --- |
| `esp32_001` | Publish | `hw827/v1/devices/esp32_001/telemetry` | Allow |
| `esp32_001` | Publish | `hw827/v1/devices/esp32_001/status` | Allow |
| `esp32_001` | Publish | `hw827/v1/devices/esp32_001/alerts` | Allow |
| `esp32_001` | Subscribe | `hw827/v1/devices/esp32_001/commands` | Allow |
| `hw827_backend` | Subscribe | `hw827/v1/devices/+/telemetry` | Allow |
| `hw827_backend` | Subscribe | `hw827/v1/devices/+/status` | Allow |
| `hw827_backend` | Subscribe | `hw827/v1/devices/+/alerts` | Allow |
| `hw827_backend` | Publish | `hw827/v1/devices/+/commands` | Allow |

Adding a second ESP32 later (`esp32_002`) only needs one new device credential + its 4 scoped rules; the backend wildcard rules already cover it.

## 4. Verify Phase 3 (Before Phase 4 Firmware Connects)
Test with **MQTTX** (<https://mqttx.app/>) or EMQX's built-in WebSocket client:
1. Connect as `hw827_backend` over **MQTT/TLS** (`mqtts://<broker>:8883`, CA signed = `emqxsl-ca.crt` or system CA) and subscribe to `hw827/v1/devices/+/telemetry`.
2. Connect as `esp32_001` over **MQTT/TLS** (`8883`) and publish a test JSON message to `hw827/v1/devices/esp32_001/telemetry` → confirm `hw827_backend` receives it.
3. Negative ACL check: try publishing as `esp32_001` to `hw827/v1/devices/esp32_002/telemetry` → confirm EMQX **denies** it.
4. Negative ACL check: try publishing as `hw827_backend` to `hw827/v1/devices/esp32_001/telemetry` → confirm EMQX **denies** it.

## 5. Next Step (Phase 4 Inputs)
Once verified, share:
- Your EMQX **broker hostname** (e.g. `xxxx.emqxsl.com`) and **TLS port** (`8883`).
- Confirmation whether `esp32_001` and `hw827_backend` auth + ACL checks passed.
- **Do NOT paste your real passwords into chat** — Phase 4 will read them from PowerShell environment variables / NVS / `.env`.
