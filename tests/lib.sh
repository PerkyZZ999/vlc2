# Shared by the scripts that run the app: source it first, `. "$(dirname "$0")/../lib.sh"`.
# It sets `root` and re-runs the calling script in a private KWin session (tools/headless.sh);
# the functions below build the app, seal its data and talk to it.

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[[ -n "${VLC2_HEADLESS:-}" ]] || exec "$root/tools/headless.sh" "$0" "$@"

# Builds the app and sets `bin`; `release` for the optimised build.
build_app() {
    if [[ "${1:-}" == release ]]; then
        cargo build -q --release --manifest-path "$root/Cargo.toml" -p vlc2-app
        bin="$root/target/release/vlc2"
    else
        cargo build -q --manifest-path "$root/Cargo.toml" -p vlc2-app
        bin="$root/target/debug/vlc2"
    fi
}

# Keeps the app's settings, library and cache under $1 and logs QML errors to stderr; the
# sound goes nowhere unless $2 is `keep-audio`.
seal() {
    export XDG_CONFIG_HOME="$1/config" XDG_DATA_HOME="$1/data" XDG_CACHE_HOME="$1/cache" QT_FORCE_STDERR_LOGGING=1
    if [[ "${2:-}" != keep-audio ]]; then export VLC2_AO=null; fi
}

# The raw JSON value of mpv property $2 over the IPC socket $1 (`VLC2_MPV_IPC`): `"text"`, 2.5, true.
mpv_get() {
    printf '{"command":["get_property","%s"]}\n' "$2" | socat - "UNIX-CONNECT:$1" 2>/dev/null | sed -n 's/.*"data":\(.*\),"request_id.*/\1/p'
}

mpv_set() {
    printf '{"command":["set_property","%s","%s"]}\n' "$2" "$3" | socat - "UNIX-CONNECT:$1" > /dev/null
}

failed=0

# expect WHAT COMMAND PATTERN: waits up to 10 s for the command's output to match.
expect() {
    for _ in $(seq 1 40); do
        if [[ "$(eval "$2")" =~ $3 ]]; then echo "ok   $1"; return; fi
        sleep 0.25
    done
    echo "FAIL $1: $(eval "$2")"
    failed=1
}

# Waits up to 15 s for process $1 to end; fails if it does not.
ends() {
    for _ in $(seq 1 60); do kill -0 "$1" 2>/dev/null || return 0; sleep 0.25; done
    return 1
}

stop() {
    kill "$1" 2>/dev/null || true
    wait "$1" 2>/dev/null || true
}

# Whether the app log $1 shows a crash or a QML error.
crashed() {
    grep -qiE "panicked|segmentation|core dumped|TypeError|ReferenceError" "$1"
}
