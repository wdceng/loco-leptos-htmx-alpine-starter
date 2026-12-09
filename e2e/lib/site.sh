# shellcheck shell=bash
# The throwaway site a run tests or scans, one way (the maintainer's go,
# 2026-12-01; as an islands app on this stack): built into target/e2e, its
# own ports, a fresh database, its own Mailpit and the server, waited for
# and stopped on every path. Sourced by e2e/run.sh, the browser lanes, and
# security/scan.sh, the scanners, each from the repo's root (`root`, the
# shell in it), with the run's ports, `site`, `smtp` and `web`, and its
# folder, `lane`.

e2e="$root/target/e2e"
export CARGO_TARGET_DIR="$e2e"
export LEPTOS_SITE_ROOT=target/e2e/site
export LOCO_ENV=e2e

# The lanes of this repo running now beside this run, a name a line: each a
# bash whose script is run.sh, its folder this repo's, this run and its own
# parents left out; and the scan (`security/scan.sh`), as `scan`, which
# serves the same site, as an islands app on this stack sees it
# (2026-12-04). Never a shell whose words name either: a waiter's
# `bash -c '…; e2e/run.sh beta'` is no lane (an islands app on this stack,
# 2026-12-01).
lanes_running() {
  local ancestors=" $$ " pid=$$ other folder here parent
  # The repo's own path, as `lsof` gives a process's: no symlink in it.
  here=$(cd "$root" && pwd -P)
  while [[ -n $pid && $pid -gt 1 ]]; do
    pid=$(ps -o ppid= -p "$pid" 2>/dev/null | tr -d ' ' || true)
    ancestors+="$pid "
  done
  for other in $(pgrep -f '^([^ ]*/)?bash ([^ ]*/)?(e2e/run\.sh |security/scan\.sh( |$))' || true); do
    [[ $ancestors == *" $other "* ]] && continue
    # A subshell of this run's own parent (a family's boot watcher) has
    # its parent's words and is no lane beside it.
    parent=$(ps -o ppid= -p "$other" 2>/dev/null | tr -d ' ' || true)
    if [[ -n $parent && $parent != 1 && $ancestors == *" $parent "* ]] &&
      [[ $(ps -o command= -p "$other" 2>/dev/null) == "$(ps -o command= -p "$parent" 2>/dev/null)" ]]; then
      continue
    fi
    # A lane may end between these reads: gone, it is no lane, and the
    # caller goes on (an islands app on this stack, 2026-12-02: run.sh
    # stopped without a word when one did).
    folder=$(lsof -a -p "$other" -d cwd -Fn 2>/dev/null | sed -n 's/^n//p') || continue
    [[ $folder == "$here" ]] || continue
    ps -o command= -p "$other" 2>/dev/null | sed -nE 's/.*e2e\/run\.sh ([a-z0-9-]+).*/\1/p; s/.*security\/scan\.sh.*/scan/p' || true
  done
}

# The site and the tests, built once; a lane a family run starts skips it
# (E2E_BUILT), several builds at once waiting on one another's lock. Never
# under a running lane: the lanes share one site, and a build rewrites its
# CSS and WASM under them. `--split`: the real lazy path.
build() {
  local others
  others=$(lanes_running)
  if [[ -n $others ]]; then
    echo "a lane or the scan is running in this repo ($(echo "$others" | sort -u | tr '\n' ' ')): start this one with E2E_BUILT=1 on the same build, or after it" >&2
    exit 1
  fi
  cargo leptos build --split
  cargo test --manifest-path e2e/Cargo.toml --no-run
  # The harness's own unit tests (e2e/src), which no lane's filter takes:
  # a broken harness stops the run before any lane starts.
  cargo test --manifest-path e2e/Cargo.toml --lib
}

# Every port given free, or the run stops.
ports_free() {
  local port
  for port in "$@"; do
    if lsof -nP -iTCP:"$port" -sTCP:LISTEN >/dev/null 2>&1; then
      echo "port $port is taken: a run still going, or something else on it" >&2
      exit 1
    fi
  done
}

# What the run started, stopped by `stop_site`; a lane adds its driver.
pids=()

# The run's database fresh (config/e2e.yaml, E2E_LANE_DIR), then its
# Mailpit, a database of its own, fresh each run: Mailpits started in the
# same second without one shared a temporary file, and a lane stopped at
# "database is locked" (an islands app on this stack). Then the server.
# Both in the background, their processes in `pids`.
start_site() {
  if ! command -v mailpit >/dev/null; then
    echo "no mailpit on this Mac: the site sends its mails to it (docs/prerequisites.md)" >&2
    exit 1
  fi
  rm -f "$lane/app_e2e.sqlite" "$lane"/app_e2e.sqlite-* "$lane/mailpit.db"*
  mailpit --database "$lane/mailpit.db" --smtp "127.0.0.1:$smtp" --listen "127.0.0.1:$web" --quiet &
  pids+=($!)
  E2E_PORT=$site E2E_LANE_DIR="${lane#"$root"/}" E2E_SMTP_PORT=$smtp "$e2e/debug/app" start >"$lane/server.log" 2>&1 &
  pids+=($!)
  # Its process, which the iOS app's start page test pauses as a site
  # that's down (e2e/src/device_ios.rs).
  echo "$!" >"$lane/server.pid"
}

# Everything in `pids` stopped, waited for. Resumed first: a server a test
# left paused would hold the signal.
stop_site() {
  local pid
  for pid in "${pids[@]}"; do
    kill -CONT "$pid" 2>/dev/null || true
    kill "$pid" 2>/dev/null || true
  done
  wait 2>/dev/null || true
}

# The site, its Mailpit and the driver, where the run has one
# (`driver_port`), up within a minute, or the run stops with their last
# words.
wait_up() {
  local waited=0
  until curl -sf "http://localhost:$site/_ping" >/dev/null && curl -sf "http://localhost:$web/livez" >/dev/null &&
    { [[ -z ${driver_port:-} ]] || curl -sf "http://localhost:$driver_port/status" >/dev/null; }; do
    if ((waited >= 60)); then
      echo "the site or the driver did not start; $lane/server.log and driver.log:" >&2
      tail -20 "$lane/server.log" "$lane/driver.log" 2>/dev/null >&2 || true
      exit 1
    fi
    sleep 1
    waited=$((waited + 1))
  done
}
