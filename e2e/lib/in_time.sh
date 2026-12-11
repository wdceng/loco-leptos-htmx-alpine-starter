# shellcheck shell=bash
# A command given `$1` seconds: its own status, or 124 once it has run out
# of time and been stopped. macOS has no `timeout`, and `simctl bootstatus
# -b` waits for good on a Simulator that never finishes booting, which
# hung its lane and the run with it, as a sister project found
# (2026-10-13). Sourced by e2e/run.sh and src-tauri/devices.sh, the one
# home of the limit (2026-12-11).
in_time() {
  local seconds=$1 waited=0 pid
  shift
  "$@" &
  pid=$!
  while kill -0 "$pid" 2>/dev/null; do
    if ((waited >= seconds * 2)); then
      kill "$pid" 2>/dev/null || true
      wait "$pid" 2>/dev/null || true
      return 124
    fi
    sleep 0.5
    waited=$((waited + 1))
  done
  wait "$pid"
}
