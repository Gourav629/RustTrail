# Phase 7 Deployment & Phase 8 Validation Guide

## Architecture
```text
HW-827 (PPG, ADC1 GPIO36)
  -> ESP32 Rust Firmware (100 Hz filter, SNTP, offline ring buffer)
  -> Wi-Fi (2.4 GHz)
  -> MQTT over TLS 8883 (Mosquitto / EMQX / flespi)
  -> Rust Axum Backend (validation, dedup, REST, WSS)
  -> PostgreSQL + TimescaleDB (hypertable, 90-day retention)
  -> Caddy (HTTPS / WSS with automatic Let's Encrypt)
  -> Flutter Android App (Riverpod, fl_chart, JWT secure storage, SQLite cache)
```

## Phase 7: Linux VPS Deployment
1. Provision a Linux VPS (Ubuntu 24.04 LTS, 1–2 vCPU, 2 GB RAM) with DNS `A` records for `api.your-domain.com` and `mqtt.your-domain.com`.
2. Firewall (expose only required public ports):
   ```bash
   sudo ufw default deny incoming
   sudo ufw allow 22/tcp
   sudo ufw allow 80/tcp
   sudo ufw allow 443/tcp
   sudo ufw allow 8883/tcp
   sudo ufw enable
   ```
3. Obtain a Let's Encrypt cert for `mqtt.your-domain.com` (e.g. `certbot certonly --standalone -d mqtt.your-domain.com`), copy `fullchain.pem` and `privkey.pem` into `deploy/mosquitto/certs/`, and create fresh production MQTT passwords (never reuse dev passwords!):
   ```bash
   mkdir -p deploy/mosquitto/certs
   docker run --rm -it -v "$(pwd)/deploy/mosquitto:/mosquitto" eclipse-mosquitto:2 \
     mosquitto_passwd -c /mosquitto/passwd esp32_001
   docker run --rm -it -v "$(pwd)/deploy/mosquitto:/mosquitto" eclipse-mosquitto:2 \
     mosquitto_passwd /mosquitto/passwd hw827_backend
   ```
4. Configure secrets and launch:
   ```bash
   cd /opt/hw827-iot/deploy
   cp .env.prod.example .env && chmod 600 .env
   nano .env
   docker compose -f docker-compose.prod.yml up -d --build
   ```
5. Switch ESP32 firmware from the local CA to ESP-IDF's public root CA bundle (`firmware/src/mqtt/client.rs`):
   - Replace `server_certificate: Some(X509::pem_until_nul(LOCAL_CA_PEM_NUL))` with `crt_bundle_attach: Some(esp_idf_svc::sys::esp_crt_bundle_attach)`.
   - Flash with `MQTT_HOST=mqtt.your-domain.com`, `MQTT_PORT=8883`, and the production `esp32_001` password.
6. Build release Android APK pointing at HTTPS/WSS:
   ```powershell
   cd E:\Antigravity\hw827-iot\mobile
   flutter build apk --release --dart-define=API_BASE_URL=https://api.your-domain.com
   ```
7. Schedule daily backups (`chmod +x deploy/backup_db.sh` + crontab entry in the script). Restore test:
   ```bash
   gunzip -c /opt/hw827-backups/hw827_<TS>.sql.gz | \
     docker compose -f /opt/hw827-iot/deploy/docker-compose.prod.yml exec -T timescaledb \
     psql -U hw827_prod -d hw827
   ```

## Phase 8: End-to-End Validation Checklist
- [ ] **Remote network isolation:** ESP32 on Wi-Fi, Android phone on cellular (mobile data) — live telemetry updates on phone dashboard.
- [ ] **Auth & ACL negative checks:**
  - `esp32_001` denied publishing to `hw827/v1/devices/esp32_002/telemetry`.
  - Unauthenticated REST/WS request returns `401`; non-owner returns `403`.
- [ ] **Idempotency & dedup:** Re-publishing the same `(device_id, boot_id, sequence, recorded_at)` inserts only 1 DB row.
- [ ] **Offline recovery:** Disconnect Wi-Fi for 30 s, confirm `buf=` increments and `dropped=0` on ESP32 serial, reconnect, confirm packets drain into TimescaleDB without gaps.
- [ ] **LWT offline alert:** Unplug ESP32 → verify `device_offline` alert appears in Flutter Alerts screen and device badge switches to **Offline**.
- [ ] **Remote command:** Tap `2s Interval` in Flutter → verify ESP32 logs `cmd: set_interval -> 2000 ms`.
- [ ] **Automated tests:**
  - Firmware pure logic: 12/12 unit tests (`calibration`, `validation`, `filter`, `offline_buffer`, `ntp`, `reconnect`, `publisher`)
  - Backend: `cargo test` → 7/7 passed
  - Flutter: `flutter test` → run after Phase 6 analyze pass
- [ ] **Metrics to record during a 10-minute run:** acquisition rate (target `100 Hz`), publish rate (`1 Hz`), end-to-end latency (ESP32 log → Flutter update), free heap (`~177 KB` baseline verified), packet loss (backend gap warnings), Wi-Fi recovery time, DB insert latency, WS stability.
