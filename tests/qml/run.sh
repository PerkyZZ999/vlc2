#!/usr/bin/env bash
# Runs the QML unit tests (tst_*.qml) offscreen.
set -euo pipefail
QT_FORCE_STDERR_LOGGING=1 QT_QPA_PLATFORM=offscreen exec /usr/lib/qt6/bin/qmltestrunner -input "$(dirname "$0")"
