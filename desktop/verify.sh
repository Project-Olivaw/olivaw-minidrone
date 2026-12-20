#!/usr/bin/env bash
# Every check of the bench app, in the order the cheapest fails first. No hardware needed: the
# tests talk to the simulated drone (the firmware's own core in the test process).
# The repository's verify script calls this; it can also be run alone from anywhere.
set -euo pipefail
cd "$(dirname "$0")"

step() { printf '\n== %s\n' "$*"; }

step "cargo fmt --check"
cargo fmt --check

step "cargo clippy --all-targets -- -D warnings"
cargo clippy --locked --all-targets -- -D warnings

step "cargo test"
cargo test --locked

step "cargo build --release"
cargo build --locked --release

step "headless run against the simulated drone (no window, no hardware)"
./target/release/mini-bench --headless --simulate --seconds 3 --no-log

printf '\ndesktop: all checks passed (nothing here was run on hardware)\n'
