"""Olivaw Minidrone simulator: the model the flight controller was designed on."""

from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]
PARAMS_TOML = REPO_ROOT / "hardware" / "params.toml"
FIXTURES = REPO_ROOT / "fixtures"
FIRMWARE = REPO_ROOT / "firmware"
