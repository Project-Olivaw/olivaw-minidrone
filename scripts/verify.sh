#!/usr/bin/env bash
# Every check this repository has that needs no hardware. Nothing here proves the drone flies:
# it proves that the parts of the repository agree with each other.
#   ./scripts/verify.sh            everything that can run on this machine
#   ./scripts/verify.sh --quick    skip the firmware build for the chip, the bench app and the phone app
# A part whose tool is not installed is reported as SKIPPED, and the last line says so.
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
QUICK=0
[ "${1:-}" = "--quick" ] && QUICK=1

PASSED=()
FAILED=()
SKIPPED=()

run() { # run <name> <dir> <command...>
  local name="$1" dir="$2"
  shift 2
  printf '\n== %s\n' "$name"
  if (cd "$ROOT/$dir" && "$@"); then PASSED+=("$name"); else FAILED+=("$name"); fi
}
skip() {
  printf '\n== %s: SKIPPED (%s)\n' "$1" "$2"
  SKIPPED+=("$1")
}
have() { command -v "$1" >/dev/null 2>&1; }

# ---------------------------------------------------------------- simulator and generated files
if have uv; then
  run "sim: ruff" sim uv run ruff check .
  run "sim: generated files are current (params.toml -> firmware, app, fixtures)" sim uv run mini check
  run "sim: pytest (loop margins, scenarios, firmware in the loop)" sim uv run pytest -q
else
  skip "sim" "uv is not installed"
fi

# ---------------------------------------------------------------- firmware, host side
if have cargo; then
  if [ -d "$ROOT/../olivaw-drone/firmware/drone-control" ]; then
    run "firmware: cargo fmt --check" firmware cargo fmt --check
    run "firmware: cargo clippy --all-targets -- -D warnings" firmware cargo clippy --all-targets -- -D warnings
    run "firmware: cargo test (safety, stop, bench, session, fixtures)" firmware cargo test
  else
    skip "firmware (host)" "check out olivaw-drone next to this repository: the control maths is its drone-control crate"
  fi
else
  skip "firmware (host)" "cargo is not installed"
fi

# ---------------------------------------------------------------- firmware, for the chip
xtensa() { # xtensa <dir> <command...>: run with the Espressif toolchain on the path
  # shellcheck disable=SC1090
  . "$HOME/export-esp.sh" && "$@"
}
if [ "$QUICK" = 1 ]; then
  skip "firmware (xtensa-esp32)" "--quick"
elif [ -f "$HOME/export-esp.sh" ] && have cargo; then
  run "mini-board: cargo fmt --check" firmware/mini-board cargo fmt --check
  run "mini-board: cargo clippy -- -D warnings (xtensa-esp32)" firmware/mini-board xtensa cargo clippy -- -D warnings
  run "mini-fw: cargo fmt --check" firmware/mini-fw cargo fmt --check
  run "mini-fw: cargo clippy -- -D warnings (xtensa-esp32)" firmware/mini-fw xtensa cargo clippy -- -D warnings
  run "mini-fw: cargo build --release (xtensa-esp32)" firmware/mini-fw xtensa cargo build --release
else
  skip "firmware (xtensa-esp32)" "no ~/export-esp.sh: cargo install espup && espup install"
fi

# ---------------------------------------------------------------- written material, drawings, scripts
run "docs: links, status line, manual steps and pictures, no emoji" . python3 scripts/check_docs.py
run "hardware and manual scripts compile" . python3 -m compileall -q hardware/schematics hardware/cad docs/manual/tools scripts
for s in "$ROOT"/scripts/*.sh "$ROOT"/hardware/cad/cad.sh; do
  bash -n "$s" || FAILED+=("bash -n $s")
done
step_canon() {
  # A STEP file with its write time dropped, entity numbers blanked and lines sorted: the same
  # model written twice. The assembly's colour styles come out in a different order on every run
  # (OCCT orders them by shape address), which renumbers the entities without changing anything.
  grep -v "^FILE_NAME(" | sed -E 's/#[0-9]+/#/g' | LC_ALL=C sort
}
cad_check() {
  # Rebuild, then compare with what is committed. A STEP file carries the time it was written:
  # a file whose only difference is that line, or the order of its entities, is put back; anything
  # else is a stale output.
  ./cad.sh >/dev/null || return 1
  local f stale=0
  while IFS= read -r f; do
    if { [ "$(git diff --numstat -- "$ROOT/$f" | cut -f1,2)" = "1	1" ] &&
      git diff -U0 -- "$ROOT/$f" | grep -q "^+FILE_NAME("; } ||
      { [[ "$f" == *.step ]] &&
        cmp -s <(step_canon < "$ROOT/$f") <(git -C "$ROOT" show "HEAD:$f" | step_canon); }; then
      git -C "$ROOT" checkout -q -- "$f"
    else
      echo "  stale CAD output: $f (run hardware/cad/cad.sh and commit)"
      stale=1
    fi
  done < <(git -C "$ROOT" diff --name-only -- hardware/cad)
  return "$stale"
}
if have uv; then
  run "hardware: CAD rebuilds from params.toml and matches what is committed" hardware/cad cad_check
else
  skip "hardware: CAD" "uv is not installed"
fi

# ---------------------------------------------------------------- the two apps, when they are here
if [ "$QUICK" = 1 ]; then
  skip "desktop" "--quick"
  skip "app" "--quick"
else
  if [ -x "$ROOT/desktop/verify.sh" ]; then
    run "desktop: its own verify.sh (fmt, clippy, tests, release build)" desktop ./verify.sh
  else
    skip "desktop" "no desktop/verify.sh"
  fi
  if [ -f "$ROOT/app/package.json" ]; then
    if have pnpm && [ -d "$ROOT/app/node_modules" ]; then
      run "app: pnpm verify (typecheck, lint, tests)" app pnpm verify
    else
      skip "app" "pnpm or app/node_modules missing: cd app && pnpm install"
    fi
  else
    skip "app" "no app/"
  fi
fi

# ---------------------------------------------------------------- summary
printf '\n================ verify\n'
for n in "${PASSED[@]:-}"; do [ -n "$n" ] && printf '  ok       %s\n' "$n"; done
for n in "${SKIPPED[@]:-}"; do [ -n "$n" ] && printf '  SKIPPED  %s\n' "$n"; done
for n in "${FAILED[@]:-}"; do [ -n "$n" ] && printf '  FAILED   %s\n' "$n"; done
printf '%d passed, %d skipped, %d failed\n' "${#PASSED[@]}" "${#SKIPPED[@]}" "${#FAILED[@]}"
if [ "${#FAILED[@]}" -gt 0 ]; then
  echo "verify: FAILED"
  exit 1
fi
if [ "${#SKIPPED[@]}" -gt 0 ]; then
  echo "verify: green, with parts skipped (see above). No hardware was involved in any check."
else
  echo "verify: green. No hardware was involved in any check."
fi
