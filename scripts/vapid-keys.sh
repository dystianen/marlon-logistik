#!/usr/bin/env bash
# Generates a VAPID private key for Web Push. Paste the output into .env.
# The backend derives the public key from it.
set -euo pipefail
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
openssl ecparam -name prime256v1 -genkey -noout -out "$tmp"
b64url() { base64 | tr '+/' '-_' | tr -d '=\n'; }
# EC private key DER: 7 header bytes, then the 32-byte private scalar.
priv=$(openssl ec -in "$tmp" -outform DER 2>/dev/null | tail -c +8 | head -c 32 | b64url)
echo "VAPID_PRIVATE_KEY=$priv"
