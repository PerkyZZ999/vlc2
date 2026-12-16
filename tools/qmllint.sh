#!/usr/bin/env bash
# Lints every QML file of the app with qmllint, plus the maintainer's BestPractices plugin
# (../QtQmlBestPractices) when it loads with this Qt.
# Fails when any warning category goes above tests/qmllint-baseline.txt (a ratchet:
# lower the numbers as findings are fixed; never raise them to pass).
# Usage: tools/qmllint.sh [--update-baseline]
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
qmllint="${QMLLINT:-/usr/lib/qt6/bin/qmllint}"
plugin="${QML_BEST_PRACTICES:-$root/../QtQmlBestPractices/build}"
baseline="$root/tests/qmllint-baseline.txt"
# Lint-only type descriptions of the Rust bridges and Vlc2.Video (not used by the app).
python3 "$root/tools/qmllint-types.py" "$root/target/qmllint-types" > /dev/null
args=(-I "$root/crates/vlc2-app/qml" -I "$root/target/qmllint-types")
# `--list-plugins` prints nothing on Qt 6.12, so probe with a file the plugin must flag.
probe="$(mktemp --suffix=.qml)"
trap 'rm -f "$probe"' EXIT
printf 'import QtQuick 2.15\nItem {}\n' > "$probe"
if [[ -d "$plugin" ]] && "$qmllint" -P "$plugin" --Plugin.BestPractices.versioned-imports warning "$probe" 2>&1 | grep -q 'Plugin.BestPractices'; then
    args+=(-P "$plugin")
    for c in prefer-typed-properties layout-child-geometry versioned-imports no-state-in-delegates \
        imperative-completed-assignment native-style-customization prefer-interaction-signals redundant-window-import; do
        args+=(--Plugin.BestPractices.$c warning)
    done
else
    echo "note: BestPractices plugin not loaded from $plugin (rebuild it for this Qt); built-in checks only" >&2
fi
mapfile -d '' files < <(find "$root/crates/vlc2-app/qml" -name '*.qml' -print0 | sort -z)
out="$("$qmllint" "${args[@]}" "${files[@]}" 2>&1 || true)"
counts="$(grep -E '^(Warning|Info): ' <<<"$out" | grep -oE '\[[A-Za-z.-]+\]$' | tr -d '[]' | sort | uniq -c | awk '{ print $2, $1 }' || true)"
if [[ "${1:-}" == --update-baseline ]]; then
    printf '%s\n' "$counts" > "$baseline"
    echo "baseline written:"; cat "$baseline"; exit 0
fi
printf '%s\n' "$out" > "$root/target/qmllint.log" 2>/dev/null || true
fail=0
while read -r category count; do
    [[ -n "$category" ]] || continue
    allowed="$(awk -v c="$category" '$1 == c { print $2 }' "$baseline")"
    printf '%-40s %5s (baseline %s)\n' "$category" "$count" "${allowed:-0}"
    if (( count > ${allowed:-0} )); then fail=1; fi
done <<<"$counts"
if (( fail )); then echo "qmllint: FAIL (new findings; full output in target/qmllint.log)"; exit 1; fi
echo "qmllint: PASS"
