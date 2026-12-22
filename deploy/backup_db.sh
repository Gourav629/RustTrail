#!/usr/bin/env bash
# Daily TimescaleDB backup with 14-day retention.
# Crontab: 0 3 * * * /opt/hw827-iot/deploy/backup_db.sh >> /var/log/hw827-backup.log 2>&1
set -euo pipefail

BACKUP_DIR="/opt/hw827-backups"
TIMESTAMP="$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p "$BACKUP_DIR"

docker compose -f /opt/hw827-iot/deploy/docker-compose.prod.yml exec -T timescaledb \
  pg_dump -U "${POSTGRES_USER:-hw827_prod}" -d hw827 | gzip > "${BACKUP_DIR}/hw827_${TIMESTAMP}.sql.gz"

find "$BACKUP_DIR" -name "hw827_*.sql.gz" -mtime +14 -delete
echo "Backup complete: ${BACKUP_DIR}/hw827_${TIMESTAMP}.sql.gz"
