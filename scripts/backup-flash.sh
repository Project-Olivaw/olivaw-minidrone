#!/usr/bin/env bash
# Read the whole flash of the ESP32 DevKit into backups/ BEFORE anything is written to it, so
# whatever the board shipped with can be put back. docs/05-stock-firmware.md.
#   ./scripts/backup-flash.sh [serial port] [size, default: what the chip reports, else 4MB]
# Restore:  ./scripts/restore-flash.sh backups/<file>.bin [serial port]
# PROPELLERS OFF, battery unplugged: the board is powered from USB for this.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PORT_ARGS=()
[ "${1:-}" ] && PORT_ARGS=(--port "$1")
command -v espflash >/dev/null || { echo "espflash not found: cargo install espflash" >&2; exit 1; }

echo "==> asking the chip what it is"
INFO="$(espflash board-info "${PORT_ARGS[@]}")"
echo "$INFO"
SIZE="${2:-$(echo "$INFO" | sed -n 's/^Flash size:[[:space:]]*\([0-9]*\)MB.*/\1/p')}"
SIZE="${SIZE:-4}"
SIZE="${SIZE%MB}"
BYTES=$((SIZE * 1024 * 1024))

mkdir -p "$ROOT/backups"
OUT="$ROOT/backups/devkit-$(date +%Y%m%d-%H%M%S)-${SIZE}MB.bin"
echo "==> reading ${SIZE} MB (takes a few minutes at 115200 baud) into $OUT"
espflash read-flash "${PORT_ARGS[@]}" 0x0 "$BYTES" "$OUT"

GOT="$(wc -c < "$OUT" | tr -d ' ')"
[ "$GOT" = "$BYTES" ] || { echo "the file is $GOT bytes, expected $BYTES: do not trust it, run again" >&2; exit 1; }
echo "==> $GOT bytes. SHA-256:"
shasum -a 256 "$OUT" | tee "$OUT.sha256"
echo "==> read it a second time and compare the two hashes before flashing anything (docs/05)."
