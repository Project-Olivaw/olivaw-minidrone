#!/usr/bin/env bash
# Serial log of the running firmware (close the desktop app first: one program per port).
#   ./scripts/monitor.sh [serial port]
set -euo pipefail
PORT_ARGS=()
[ "${1:-}" ] && PORT_ARGS=(--port "$1")
exec espflash monitor --chip esp32 "${PORT_ARGS[@]}"
