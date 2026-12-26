#!/usr/bin/env bash
# Start (idempotent) a local Postgres 16 for dev/test via podman.
set -euo pipefail

NAME=armada-db

if ! podman container exists "$NAME"; then
  podman run -d --name "$NAME" \
    -e POSTGRES_USER=armada \
    -e POSTGRES_PASSWORD=armada \
    -e POSTGRES_DB=armada \
    -p 5433:5432 \
    -v armada-pgdata:/var/lib/postgresql/data \
    docker.io/library/postgres:16
elif [ "$(podman inspect -f '{{.State.Running}}' "$NAME")" != "true" ]; then
  podman start "$NAME"
fi

for _ in $(seq 1 30); do
  if podman exec "$NAME" pg_isready -U armada -d armada >/dev/null 2>&1; then
    echo "postgres ready on localhost:5433"
    exit 0
  fi
  sleep 1
done
echo "postgres did not become ready" >&2
exit 1
