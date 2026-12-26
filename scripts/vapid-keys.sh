#!/usr/bin/env bash
# Generates a VAPID key pair for Web Push. Paste the output into .env.
set -euo pipefail
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
openssl ecparam -name prime256v1 -genkey -noout -out "$tmp"
b64url() { base64 | tr '+/' '-_' | tr -d '=\n'; }
# EC private key DER: 7 header bytes, then the 32-byte private scalar.
priv=$(openssl ec -in "$tmp" -outform DER 2>/dev/null | tail -c +8 | head -c 32 | b64url)
# Public key DER ends with the 65-byte uncompressed point.
pub=$(openssl ec -in "$tmp" -pubout -outform DER 2>/dev/null | tail -c 65 | b64url)
echo "VAPID_PUBLIC_KEY=$pub"
echo "VAPID_PRIVATE_KEY=$priv"
echo "VAPID_SUBJECT=mailto:ganti@email-anda.com"
