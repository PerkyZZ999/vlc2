#!/usr/bin/env bash
# Screen-reader pass in a private KWin session. Usage: tests/a11y/run.sh
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo build -q -p vlc2-app
exec tools/headless.sh python3 tests/a11y/check.py
