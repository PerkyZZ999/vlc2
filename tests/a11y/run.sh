#!/usr/bin/env bash
# Screen-reader pass in a private KWin session. Usage: tests/a11y/run.sh
set -euo pipefail
. "$(dirname "$0")/../lib.sh"
build_app
exec python3 "$root/tests/a11y/check.py"
