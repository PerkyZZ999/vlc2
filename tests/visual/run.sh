#!/usr/bin/env bash
# Renders every scene in cases.txt and compares it with its Figma reference.
# Usage: tests/visual/run.sh [scene-filter]   (runs in a private KWin session, see tools/headless.sh)
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../.." && pwd)"
[[ -n "${VLC2_HEADLESS:-}" ]] || exec "$root/tools/headless.sh" "$0" "$@"
out="$here/out"
mkdir -p "$out"
cargo build -q --manifest-path "$root/Cargo.toml" -p vlc2-app -p visual-diff
bin="$root/target/debug"

failed=0
while read -r scene ref backdrop blur ratio masks; do
    [[ -z "$scene" || "$scene" == \#* ]] && continue
    [[ -n "${1:-}" && "$scene" != *"$1"* ]] && continue
    shot="$out/$scene.png"
    QT_FORCE_STDERR_LOGGING=1 timeout 20 "$bin/vlc2" --scene "$scene" --scene-background "$backdrop" --fixtures "$here/fixtures" --screenshot "$shot" ||
        { echo "$scene: no screenshot"; failed=1; continue; }
    mask_args=()
    for m in $masks; do mask_args+=(--mask "$m"); done
    printf '%-12s ' "$scene"
    if ! "$bin/visual-diff" "$here/$ref" "$shot" --background "$backdrop" --blur "$blur" \
        --max-fail-ratio "$ratio" --diff "$out/$scene-diff.png" "${mask_args[@]}"; then
        failed=1
    fi
done < "$here/cases.txt"
exit $failed
