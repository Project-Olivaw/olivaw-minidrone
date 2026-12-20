#!/usr/bin/env bash
# Rebuilds every CAD output from params.toml: the assembly STEP, one STEP and one STL per printed
# part, and CAD_REPORT.md. Needs uv.
set -euo pipefail
cd "$(dirname "$0")"
uv run --python 3.12 --with cadquery python build.py
