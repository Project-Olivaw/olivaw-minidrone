#!/usr/bin/env bash
# Build mini-fw and flash it to the ESP32 DevKit V1 over USB, then open the serial monitor.
#   ./scripts/flash.sh [serial port]
# PROPELLERS OFF. This firmware has never run on the board until you have done docs/07.
# Back up what is on the board first: ./scripts/backup-flash.sh (docs/05).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck disable=SC1090
. "$HOME/export-esp.sh" 2>/dev/null || { echo "$HOME/export-esp.sh not found: cargo install espup && espup install" >&2; exit 1; }
PORT_ARGS=()
[ "${1:-}" ] && PORT_ARGS=(--port "$1")

echo "==> PROPELLERS OFF? Battery unplugged or within reach? Stock firmware backed up? (Ctrl-C to stop, Enter to go on)"
read -r _

echo "==> building mini-fw"
(cd "$ROOT/firmware/mini-fw" && cargo build --release)
exec espflash flash --chip esp32 "${PORT_ARGS[@]}" --monitor "$ROOT/firmware/target-xtensa/xtensa-esp32-none-elf/release/mini-fw"
