#!/usr/bin/env bash
# Write a full flash image back at address 0: a backup made by backup-flash.sh, or the vendor's
# merged binary downloaded from their public repository (docs/05-stock-firmware.md says where;
# it is not kept in this repository).
#   ./scripts/restore-flash.sh <image.bin> [serial port]
# PROPELLERS OFF, battery unplugged.
set -euo pipefail
IMAGE="${1:?usage: restore-flash.sh <image.bin> [serial port]}"
[ -f "$IMAGE" ] || { echo "$IMAGE: no such file" >&2; exit 1; }
PORT_ARGS=()
[ "${2:-}" ] && PORT_ARGS=(--port "$2")
command -v espflash >/dev/null || { echo "espflash not found: cargo install espflash" >&2; exit 1; }

echo "==> $(wc -c < "$IMAGE" | tr -d ' ') bytes, SHA-256 $(shasum -a 256 "$IMAGE" | cut -d' ' -f1)"
echo "==> this OVERWRITES the board's flash from address 0. PROPELLERS OFF? (Ctrl-C to stop, Enter to go on)"
read -r _
exec espflash write-bin "${PORT_ARGS[@]}" 0x0 "$IMAGE"
