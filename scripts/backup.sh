#!/usr/bin/env bash
# Backup database + delivery-note photos. Run from the repo root on the server:
#   ./scripts/backup.sh /srv/backups/armada
# Keeps the 14 newest backups of each kind.
set -euo pipefail

DEST=${1:-./backups}
STAMP=$(date +%Y%m%d-%H%M)
mkdir -p "$DEST"
set -a; [ -f .env ] && . ./.env; set +a
USER=${POSTGRES_USER:-armada}
DB=${POSTGRES_DB:-armada}

podman compose exec -T db pg_dump -U "$USER" -d "$DB" -Fc > "$DEST/armada-$STAMP.dump"

# The uploads volume, read through the backend container's mount.
podman compose exec -T backend tar czf - -C /data uploads > "$DEST/armada-uploads-$STAMP.tar.gz"

for pattern in 'armada-[0-9]*.dump' 'armada-uploads-*.tar.gz'; do
  ls -1t "$DEST"/$pattern 2>/dev/null | tail -n +15 | xargs -r rm --
done

ls -la "$DEST/armada-$STAMP.dump" "$DEST/armada-uploads-$STAMP.tar.gz"
