#!/usr/bin/env bash
# The browser tests (docs/testing.md, "Browser tests"), in the lanes an
# islands app on this stack runs them in:
#
#   e2e/run.sh chrome|edge|firefox|safari [cargo nextest's filter and flags]
#   e2e/run.sh iphone|ipad-air|android|android-tablet [cargo nextest's filter and flags]
#   e2e/run.sh desktop|phones|tablets|main|high|all [cargo nextest's filter and flags]
#   e2e/run.sh chrome-low|firefox-low|iphone-low|ipad-air-low|android-low|android-tablet-low|low [...]
#   e2e/run.sh chrome-beta|edge-beta|firefox-beta|safari-beta|beta [...]
#   e2e/run.sh app-android-17|app-ios-27|app-ipad-27 [cargo nextest's filter and flags]
#   e2e/run.sh apps (the three, one after another) [...]
#
# Builds the site into target/e2e (its own target folder and site, so the
# watch loop's binary and target/site are never touched) and runs the tests
# in e2e/tests through cargo-nextest, one at a time, a failure tried once
# more (e2e/.config/nextest.toml), in a browser's lane: its own site with a
# fresh database (LOCO_ENV=e2e, config/e2e.yaml) and its own driver, each on
# the lane's ports, its files in target/e2e/<browser>/ (the database, the
# server's and the driver's logs, what a failed test's page showed in
# failures/), all stopped whatever the tests did.
#
#   browser         site  driver
#   chrome          5160  9515
#   edge            5161  9516
#   firefox         5162  9517
#   safari          5163  9518
#   iphone          5164  9519  Safari, iOS Simulator
#   android         5166  9521  Chrome, emulator 5560
#   android-tablet  5167  9522  Chrome, emulator 5562
#   ipad-air        5168  9523  Safari, iOS Simulator
#
# One iPad, the Air upright, the middle layout: the 13-inch iPad's two
# lanes (5165 and 5172) drew the desktop layout, which the
# Android tablet on its side and the Mac's Safari draw, as an islands app
# on this stack has it (2026-12-08).
#
# The low bar: each lane's twin on the oldest version the site supports,
# about 30 months back (docs/testing.md, "The Low Bar"), the same tests,
# another binary (`E2E_BINARY`) or device. Edge and the Mac's Safari have
# none: no old Edge to download, and Safari comes with macOS.
#
#   chrome-low          5169  9524  Chrome for Testing 124, Android 15's Chrome
#   firefox-low         5170  9525  Firefox 128, Tailwind v4's floor
#   iphone-low          5171  9526  Safari, iOS 17.5 Simulator
#   ipad-air-low        5173  9528  Safari, iOS 17.5 Simulator
#   android-low         5174  9529  Chrome 124, Android 15, emulator 5564
#   android-tablet-low  5175  9530  Chrome 124, Android 15, emulator 5566
#
# Their browsers in E2E_LOW (~/Library/Caches/e2e-floor), their iOS
# E2E_IOS_LOW, their AVDs android-phone-low and android-tablet-low
# (E2E_AVD_PHONE_LOW, E2E_AVD_TABLET_LOW; docs/testing.md, The Low Bar).
#
# The beta bar: the four desktop lanes' twins on the browsers' next
# releases, each its own binary and driver, to see a browser's change
# before visitors do. No device: a phone's browser is the same engine as a
# desktop's, and an iOS beta comes only with an Xcode beta.
#
#   chrome-beta         5176  9531  Chrome for Testing, the Beta channel
#   edge-beta           5177  9532  Edge Beta
#   firefox-beta        5178  9533  Firefox Developer Edition
#   safari-beta         5179  9534  Safari Technology Preview
#
# The apps' lanes, each app a debug build for the lane's site
# (src-tauri/app-for.sh), each on its platform's newest system alone, the
# lane named by its major (`app_systems` below; a new major renames its
# lane). `app-android-17`, the Android app on the Play image's
# emulator, its webview driven by the chromedriver of the webview's own
# version, which attaches to the running app; the system's side (what
# Android shows on top, its Back) through adb. `app-ios-27`, the iOS app on an
# iPhone Simulator of its own (E2E_IPHONE_APP), driven by Appium's XCUITest
# driver, which starts it: its webview the page's context, the system's
# side (the home screen, Safari on top) the native one, WebDriverAgent on
# 8200 and the lane's number (E2E_WDA_PORT). `app-ipad-27`, the same universal
# app on an iPad Simulator of its own (E2E_IPAD_APP), in the iPad's own
# layout, the same tests. Each runs the boot test and its app's own tests
# alone (e2e/tests/app.rs, app_ios.rs), which every other lane leaves out;
# `apps` runs the three one after another, in no other family, run when
# the app changes. As an islands app on this stack tests its own. The
# Android lane's AVD is that app's lane's too: never the two at once. With
# E2E_APP_RELEASE=1, an app's lane on a release build, its starts and what
# R8 or a store's build could break alone, in target/e2e/<lane>-release/;
# run only when the maintainer calls the app lanes.
#
#   app-android-17      5180  9535  the Android app, android-phone-full, emulator 5570
#   app-ios-27          5182  9537  the iOS app, Appium, iPhone 18 Pro Max Simulator
#   app-ipad-27         5183  9538  the iOS app, Appium, iPad Pro 11-inch (M5) Simulator
#
# 5181 is the scan's site (security/scan.sh). One app lane of a platform at
# a time: app-ios-27 and app-ipad-27 build into the same folder
# (src-tauri/app-for.sh), and a lock in target/e2e refuses the second.
#
# Chrome for Testing and the drivers in E2E_BETA (~/Library/Caches/e2e-beta):
# the highest chrome-<N> there with its chromedriver-<N>, Edge Beta with the
# msedgedriver-<N> of its major version; Edge Beta, Firefox Developer
# Edition and Safari Technology Preview in /Applications, the last driven
# by its own safaridriver (docs/prerequisites.md, the beta bar).
#
# The devices' lanes start their device and shut it down after: an iOS
# Simulator (E2E_IOS, the iOS whose Simulator safaridriver can drive;
# E2E_IPHONE, E2E_IPAD_AIR, the devices on it), an Android
# emulator (the AVDs android-phone and android-tablet, E2E_AVD_PHONE and
# E2E_AVD_TABLET, the app's android-phone-full E2E_AVD_APP; docs/prerequisites.md)
# with the lane's port reversed to the Mac, so its Chrome reaches the site
# at the same address, and a chromedriver of that Chrome's own version.
#
# `desktop` builds once, then runs the four desktop browsers side by side,
# `phones` the two phones, `tablets` the two tablets, `main` the phones
# and the desktop browsers, `high` every top lane (`all` its old name, kept),
# all eight at once on an M1 with 48 GB or more, else `main` and then
# `tablets`; each lane's output in target/e2e/<browser>/run.txt, and one
# summary at the end of what each passed, failed and skipped. `low` runs
# the low bar's six in two batches, its phones and desktop browsers and
# then its tablets. `beta` runs the beta bar's four side by side. Never two
# families at once, nor beside another project's lanes: they share the
# devices. E2E_LANES runs the lanes it names instead, in order:
# E2E_LANES="android chrome" e2e/run.sh main.
#
# A full run over two Macs (e2e/full.sh) splits `high` and `low` in two
# halves, E2E_HALF: `test`, the test machine's, its Simulators and desktop
# browsers side by side; `dev`, the development Mac's, its emulators one
# at a time.
#
# CHROMEDRIVER names Chrome's driver, else the one in
# ~/Library/Caches/chromedriver (docs/prerequisites.md), else `chromedriver`
# on the PATH; its version must match Chrome's. E2E_HEADED=1 shows the
# browser's window; Safari always does.

# Bash 4 or newer (Homebrew's): a lane's family reads its last lane as
# `${browsers[-1]}`, which the Mac's own bash 3.2 has not, and under it the
# run died with words that named no cause ("bad array subscript"), as an
# islands app on this stack found (2026-11-18).
if ((BASH_VERSINFO[0] < 4)); then
  echo "e2e/run.sh needs bash 4 or newer (Homebrew's), not $BASH_VERSION: run it from a login shell (zsh -l) or put /opt/homebrew/bin first in PATH" >&2
  exit 2
fi
set -euo pipefail

# The open files every process the lane starts may hold, raised from the
# 256 a macOS shell starts with: chromedriver keeps a connection to the
# adb server open for each of its commands, and the adb server, which
# never raises its own limit, ran out 250 to 340 tests into an Android
# lane ("Too many open files", then no session; an islands app on this
# stack, 2026-11-24). The Mac's cap for a process is kern.maxfilesperproc.
ulimit -n 65536 2>/dev/null || ulimit -n "$(sysctl -n kern.maxfilesperproc)" 2>/dev/null || true

browser=${1:?"usage: e2e/run.sh chrome|edge|firefox|safari|iphone|ipad-air|android|android-tablet|desktop|phones|tablets|main|high|all, a low-bar lane (the name and -low) or low, a beta lane (a desktop browser's name and -beta) or beta, an app's lane (app-android-17, app-ios-27, app-ipad-27) or apps [cargo nextest arguments]"}
shift
# A full run's half (e2e/full.sh): `test` or `dev`, of `high` (`all`) or
# `low` alone, never beside E2E_LANES, which would win silently; anything
# else stops before the build, never the whole bar run in its place. A
# lane the bar starts (E2E_BUILT) has no half of its own: the half stays
# this run's, never exported to the lanes it starts.
case ${E2E_HALF:-} in
  '') ;;
  test | dev)
    if [[ -z ${E2E_BUILT:-} && ! $browser =~ ^(high|all|low)$ ]]; then
      echo "E2E_HALF splits high and low alone, not $browser" >&2
      exit 2
    fi
    if [[ -z ${E2E_BUILT:-} && -n ${E2E_LANES:-} ]]; then
      echo "E2E_HALF takes its own half's lanes, not E2E_LANES as well" >&2
      exit 2
    fi
    ;;
  *)
    echo "E2E_HALF is test or dev, not $E2E_HALF" >&2
    exit 2
    ;;
esac
export -n E2E_HALF 2>/dev/null || true
# A low-bar or beta lane does what its top-bar twin does, `kind` its twin's
# name.
kind=${browser%-low}
kind=${kind%-beta}
# An app's lane named by its system's major version (`app-ios-27`), `kind`
# its platform's lane with no number (`app-ios`).
app_system=
if [[ $kind =~ ^(app-android|app-ios|app-ipad)-([0-9]+)$ ]]; then
  kind=${BASH_REMATCH[1]}
  app_system=${BASH_REMATCH[2]}
fi
# The system each app's lane runs on, its platform's newest alone (the
# maintainer's call, 2026-12-09, as a sister project has them), the iOS
# Simulators' its runtime; the lane named by its major. A new major changes
# it here, in the ports' and the devices' `case` below, in
# e2e/.config/nextest.toml's profiles and in tests/scripts.rs.
declare -A app_systems=([app-android]=17 [app-ios]=27.2 [app-ipad]=27.2)
app_lanes="app-android-${app_systems[app-android]%%.*} app-ios-${app_systems[app-ios]%%.*} app-ipad-${app_systems[app-ipad]%%.*}"
if [[ -n $app_system && $app_system != "${app_systems[$kind]%%.*}" ]]; then
  echo "no lane $browser: the apps' lanes are $app_lanes, each on its platform's newest system" >&2
  exit 2
fi

root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
# This script by its full path, for the lanes a bar starts: `$0` as typed
# (`./run.sh` from e2e/) names nothing once in the repository's root.
self="$root/e2e/run.sh"
# The site's build, start and stop, shared with the scan (security/).
# shellcheck source=e2e/lib/site.sh
source "$root/e2e/lib/site.sh"

# The families' lanes, the devices first, each family longest first: a
# device boots slower beside lanes already running, and the short lanes
# fill in at the end rather than one long lane running alone.
desktop=(firefox safari chrome edge)
phones=(android iphone)
main=(android iphone firefox safari chrome edge)
tablets=(android-tablet ipad-air)
low_main=(android-low iphone-low firefox-low chrome-low)
low_tablets=(android-tablet-low ipad-air-low)
beta=(firefox-beta safari-beta chrome-beta edge-beta)
# The apps' lanes, one at a time: an app's lane runs alone.
read -ra apps <<<"$app_lanes"
# A full run's halves (E2E_HALF): the test machine's side by side, no
# emulator among them; the development Mac's emulators one at a time.
test_high=(iphone ipad-air firefox safari chrome edge)
dev_high=(android android-tablet)
test_low=(iphone-low ipad-air-low firefox-low chrome-low)
dev_low=(android-low android-tablet-low)
# The Mac it runs on: an M1 with 48 GB or more takes all eight top lanes at
# once, the devices first, every gap doubled, since an M1 boots a device
# slower than an M5 under the same load; any other Mac `main` and then
# `tablets`, nine at once having run a 24 GB Mac out of memory (the islands
# app's run, 2026-10-12). The low bar runs in its two batches on every Mac:
# its seven at once lost an emulator. E2E_DEVICE_GAPS and E2E_STAGGER
# override the gaps.
memory_gb=$(($(sysctl -n hw.memsize 2>/dev/null || echo 0) / 1073741824))
if [[ $(sysctl -n machdep.cpu.brand_string 2>/dev/null) == *"Apple M1"* ]] && ((memory_gb >= 48)); then
  all_at_once=(android-tablet android iphone ipad-air firefox safari chrome edge)
  default_gaps="20 30 40 40 40" default_stagger=5
else
  all_at_once=()
  default_gaps="10 15 20 20 20" default_stagger=3
fi
if [[ -n ${E2E_LANES:-} ]]; then
  read -ra lanes_named <<<"$E2E_LANES"
fi

# A command given `$1` seconds: its own status, or 124 once it has run out
# of time and been stopped. macOS has no `timeout`, and `simctl bootstatus
# -b` waits for good on a Simulator that never finishes booting, which
# hung its lane and the run with it, as a sister project found
# (2026-10-13).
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

# Whether a lane starts a device, a Simulator or an emulator.
is_device() {
  local twin=${1%-low}
  [[ $twin == iphone || $twin == ipad-air || $twin == android || $twin == android-tablet || $twin =~ ^app-(android|ios|ipad)-[0-9]+$ ]]
}

# A lane's last results taken away before a family starts it, so a lane
# refused before its tests (an app lane beside another) shows none, never
# the last run's counts under this run's hash.
fresh_lane() {
  rm -f "$e2e/$1/nextest.txt" "$e2e/$1/boot.txt" "$e2e/$1/skipped.txt" "$e2e/$1/no-session" \
    "$e2e/$1/not-run.txt" "$e2e/$1/engine.txt" "$e2e/$1/started.txt"
}

# A lane's line from nextest's summary in its output: a skipped test is a
# pass to the runner, counted apart from the lane's skipped.txt
# (e2e/src/page.rs, `Page::skip`), a test that passed on its retry flaky;
# then the tests that failed or were flaky, and where the pages they left
# are kept.
summary() {
  local lane=$1 out=$2
  local line passed flaky failed skipped=0
  line=$(grep -sE '^ *Summary \[' "$out" | tail -1 || true)
  # No summary: the lane stopped before its tests (no boot, a port taken),
  # said so, never counts that read as nothing failed, as an islands app
  # on this stack says it (2026-12-03).
  if [[ -z $line ]]; then
    echo "== $lane: did not run, nextest left no summary (target/e2e/$lane/run.txt)"
    return 0
  fi
  passed=$(grep -oE '[0-9]+ passed' <<<"$line" | grep -oE '[0-9]+' || echo 0)
  flaky=$(grep -oE '[0-9]+ flaky' <<<"$line" | grep -oE '[0-9]+' || echo 0)
  failed=$(grep -oE '[0-9]+ (exec failed|failed|timed out)' <<<"$line" | grep -oE '^[0-9]+' | paste -sd+ - | bc || echo 0)
  # A run cut short ("12/40 tests run"): the tests it never ran count as
  # failed, so the lane is never logged green.
  if [[ $line =~ ([0-9]+)/([0-9]+)\ tests?\ run ]]; then
    failed=$((${failed:-0} + BASH_REMATCH[2] - BASH_REMATCH[1]))
  fi
  if [[ -f $e2e/$lane/skipped.txt ]]; then
    skipped=$(sort -u "$e2e/$lane/skipped.txt" | wc -l | tr -d ' ')
  fi
  echo "== $lane: $((passed - flaky - skipped)) passed, $((flaky)) flaky, $((${failed:-0})) failed, $skipped skipped"
  # The engine the tests really talked to, as its first session's driver
  # said it (e2e/src/session.rs).
  if [[ -s $e2e/$lane/engine.txt ]]; then
    echo "   engine: $(head -1 "$e2e/$lane/engine.txt")"
  fi
  # A lane whose driver stopped opening sessions, or whose pages stopped
  # answering (e2e/src/session.rs): said once, with why, the tests it never
  # ran counted and listed in their file, not a line each.
  if [[ -f $e2e/$lane/no-session ]]; then
    local not_run=0
    if [[ -f $e2e/$lane/not-run.txt ]]; then
      not_run=$(sort -u "$e2e/$lane/not-run.txt" | wc -l | tr -d ' ')
    fi
    echo "   BROKEN: no session on this lane since $(cat "$e2e/$lane/no-session")"
    echo "   $not_run tests not run after it: target/e2e/$lane/not-run.txt"
  else
    sed -n '/^ *Summary \[/,$p' "$out" 2>/dev/null | grep -E '^ *(TRY [0-9]+ )?(FAIL|XFAIL|FLAKY|TIMEOUT|SIG[A-Z]+) ' || true
  fi
  # The five slowest, so a test that grows slow shows without a search.
  grep -sE '^ +PASS \[' "$out" | sed -E 's/^ +PASS \[ *([0-9.]+)s\] \([^)]*\) [^ ]+ /   \1 s  /' |
    sort -rn | head -5 || true
  if [[ -n $(ls -A "$e2e/$lane/failures" 2>/dev/null) ]]; then
    echo "   what the failed pages showed: target/e2e/$lane/failures/"
  fi
}

# Why a lane stopped before its tests, in its own words: the first line of
# its run.txt that says so, never the last.
stopped_because='^(port .* is taken|the site or the driver did not start|Safari is open|Safari Technology Preview is open|no |the .* did not boot|did not boot |chromedriver |the emulator crashed|emulator [0-9.]+ crashes|the low bar.s (Chrome|[a-z]+-low) is|the (iOS )?app.s build failed|the (iOS )?app would not install)'

# Each lane's boot said as soon as it is known, while the others still
# start (the lane's boot.txt, written by the lane below): "booted ipad-air
# in 34 s", or "did not boot" with why.
watch_boots() {
  local names=("$@") told=() name said
  # Ended with the run too (`$$`, the run's own shell): a run stopped by
  # Ctrl-C or a kill leaves no lane to write its line.
  while ((${#told[@]} < ${#names[@]})) && kill -0 $$ 2>/dev/null; do
    for name in "${names[@]}"; do
      [[ " ${told[*]} " == *" $name "* ]] && continue
      [[ -s $e2e/$name/boot.txt ]] || continue
      said=$(cat "$e2e/$name/boot.txt")
      if [[ $said == *"run.txt)" ]]; then
        said="did not boot $name: $(grep -m1 -E "$stopped_because" "$e2e/$name/run.txt" 2>/dev/null | cut -c1-200 || true)"
      fi
      echo "== $said"
      told+=("$name")
    done
    sleep 2
  done
}

# A family's lanes side by side, each one's output in its run.txt; `failed`
# set when any lane failed.
family() {
  local browsers=("$@")
  local lanes=()
  for each in "${browsers[@]}"; do rm -f "$e2e/$each/boot.txt"; done
  watch_boots "${browsers[@]}" &
  local watching=$!
  # Ctrl-C stops the lanes too: started with `&` in a script, they ignore
  # SIGINT, and would boot their devices and run on with nobody waiting.
  # TERM runs each lane's own `stop`.
  trap 'kill -TERM "${lanes[@]}" "$watching" 2>/dev/null; wait; exit 130' INT TERM
  # The gap after each device's lane, one a device in their order, growing
  # as each later device boots beside more already running.
  local device_gaps
  read -ra device_gaps <<<"${E2E_DEVICE_GAPS:-$default_gaps}"
  local device=0
  for each in "${browsers[@]}"; do
    mkdir -p "$e2e/$each"
    fresh_lane "$each"
    E2E_BUILT=1 "$self" "$each" "${cargo_args[@]}" >"$e2e/$each/run.txt" 2>&1 &
    lanes+=($!)
    # Started apart, as a ramp-up, not in one breath: after a device's lane
    # the next of E2E_DEVICE_GAPS, after a browser's E2E_STAGGER.
    if [[ $each != "${browsers[-1]}" ]]; then
      if is_device "$each"; then
        sleep "${device_gaps[device]:-${device_gaps[-1]}}"
        device=$((device + 1))
      else
        sleep "${E2E_STAGGER:-$default_stagger}"
      fi
    fi
  done
  for at in "${!browsers[@]}"; do
    wait "${lanes[$at]}" || failed=1
  done
  # The watcher's last turn, then stopped: a lane killed outright never
  # writes its line, and the run does not wait on it.
  for _ in 1 2 3 4 5; do kill -0 "$watching" 2>/dev/null || break; sleep 1; done
  kill "$watching" 2>/dev/null || true
  wait "$watching" 2>/dev/null || true
  trap - INT TERM
}

# An app's lane alone, and no lane beside one (as an islands app on this
# stack keeps them, 2026-11-18): an app's emulator or Simulator beside
# other devices stopped answering its driver, and a Safari lane's restart
# of the Simulators would take an app lane's down with it.
running=$(lanes_running)
app_lane='^(apps|app-(android|ios|ipad)-[0-9]+)$'
if [[ $browser =~ $app_lane && -n $running ]]; then
  echo "no app lane beside other lanes: $(echo "$running" | sort -u | tr '\n' ' ')running in this repo; an app's lane runs alone" >&2
  exit 1
fi
if [[ ! $browser =~ $app_lane ]] && grep -qE "$app_lane" <<<"$running"; then
  echo "no lane beside an app lane: $(grep -E '^app' <<<"$running" | sort -u | tr '\n' ' ')running in this repo; it runs alone" >&2
  exit 1
fi

# The apps' bar with E2E_IOS_CHECKOUT, a clean checkout of its own: the
# iPhone's and the iPad's lanes there beside Android's here (as an islands
# app on this stack runs them, 2026-11-28). Refused before the build where
# it is this one, has changes a checkout would throw away, or is none; at
# this commit before Android's lane starts. The other checkout builds only
# once Android's lane's tests begin, never two builds at once, then the
# iPhone's and the iPad's one after the other.
if [[ $browser == apps && -n ${E2E_IOS_CHECKOUT:-} ]]; then
  beside=$(cd "$E2E_IOS_CHECKOUT" 2>/dev/null && pwd) || beside=
  if [[ -z $beside || $beside == "$root" ]] || ! git -C "$beside" rev-parse --git-dir >/dev/null 2>&1 ||
    [[ -n $(git -C "$beside" status --porcelain) ]]; then
    echo "E2E_IOS_CHECKOUT=$E2E_IOS_CHECKOUT: a clean checkout of its own, not this one" >&2
    exit 2
  fi
  git -C "$beside" checkout -q --force --detach "$(git rev-parse HEAD)"
  build
  failed=0
  android=${apps[0]}
  fresh_lane "$android"
  mkdir -p "$e2e/$android"
  since=$(mktemp)
  E2E_BUILT=1 "$self" "$android" "$@" >"$e2e/$android/run.txt" 2>&1 &
  android_pid=$!
  ios_pid=
  # A stop ends both lanes, each by its own stop.
  trap 'kill -TERM "$android_pid" $ios_pid 2>/dev/null; exit 130' INT TERM
  until [[ $e2e/$android/nextest.txt -nt $since ]] || ! kill -0 "$android_pid" 2>/dev/null; do sleep 5; done
  rm -f "$since"
  for each in "${apps[@]:1}"; do
    # `exec`, so the pid stopped is the lane's own, not a subshell's.
    (cd "$beside" && exec "$beside/e2e/run.sh" "$each" "$@") &
    ios_pid=$!
    wait "$ios_pid" || failed=1
  done
  ios_pid=
  wait "$android_pid" || failed=1
  trap - INT TERM
  summary "$android" "$e2e/$android/nextest.txt"
  grep -E "$stopped_because" "$e2e/$android/run.txt" || true
  for each in "${apps[@]:1}"; do summary "$each" "$beside/target/e2e/$each/nextest.txt"; done
  exit "$failed"
fi

if [[ $browser =~ ^(desktop|phones|tablets|main|high|all|low|beta|apps)$ ]]; then
  cargo_args=("$@")
  build
  failed=0
  if [[ -n ${lanes_named[*]:-} ]]; then
    browsers=("${lanes_named[@]}") && family "${lanes_named[@]}"
  elif [[ ${E2E_HALF:-} == test && $browser =~ ^(high|all|low)$ ]]; then
    if [[ $browser == low ]]; then browsers=("${test_low[@]}"); else browsers=("${test_high[@]}"); fi
    family "${browsers[@]}"
  elif [[ ${E2E_HALF:-} == dev && $browser =~ ^(high|all|low)$ ]]; then
    if [[ $browser == low ]]; then browsers=("${dev_low[@]}"); else browsers=("${dev_high[@]}"); fi
    for each in "${browsers[@]}"; do family "$each"; done
  else
    case $browser in
      desktop) browsers=("${desktop[@]}") && family "${desktop[@]}" ;;
      phones) browsers=("${phones[@]}") && family "${phones[@]}" ;;
      tablets) browsers=("${tablets[@]}") && family "${tablets[@]}" ;;
      main) browsers=("${main[@]}") && family "${main[@]}" ;;
      # Every top lane: all eight at once on a big M1, else `main` and then
      # `tablets`, never more than three devices at once.
      high | all)
        if [[ -n ${all_at_once[*]:-} ]]; then
          browsers=("${all_at_once[@]}") && family "${all_at_once[@]}"
        else
          browsers=("${main[@]}" "${tablets[@]}")
          family "${main[@]}"
          family "${tablets[@]}"
        fi
        ;;
      low)
        browsers=("${low_main[@]}" "${low_tablets[@]}")
        family "${low_main[@]}"
        family "${low_tablets[@]}"
        ;;
      beta) browsers=("${beta[@]}") && family "${beta[@]}" ;;
      # The three apps' lanes one after another, after a change of the app.
      apps)
        browsers=("${apps[@]}")
        for each in "${apps[@]}"; do family "$each"; done
        ;;
    esac
  fi
  for each in "${browsers[@]}"; do
    out="$e2e/$each/run.txt"
    summary "$each" "$e2e/$each/nextest.txt"
    grep -E 'panicked' -A2 "$out" | grep -vE '^--|RUST_BACKTRACE' | cut -c1-400 || true
    # A lane that stopped before its tests (a port taken, its boot) or
    # whose emulator crashed.
    grep -E "$stopped_because" "$out" || true
  done
  exit "$failed"
fi

# The lanes' numbers, as the islands app on this stack has them.
case $browser in
  chrome) n=0 ;;
  edge) n=1 ;;
  firefox) n=2 ;;
  safari) n=3 ;;
  iphone) n=4 ;;
  # 5 and 12 were the 13-inch iPad's two lanes.
  android) n=6 ;;
  android-tablet) n=7 ;;
  ipad-air) n=8 ;;
  chrome-low) n=9 ;;
  firefox-low) n=10 ;;
  iphone-low) n=11 ;;
  ipad-air-low) n=13 ;;
  android-low) n=14 ;;
  android-tablet-low) n=15 ;;
  chrome-beta) n=16 ;;
  edge-beta) n=17 ;;
  firefox-beta) n=18 ;;
  safari-beta) n=19 ;;
  app-android-17) n=20 ;;
  # 21 is the scan's (security/scan.sh).
  app-ios-27) n=22 ;;
  app-ipad-27) n=23 ;;
  *)
    echo "unknown browser: $browser (chrome, edge, firefox, safari, iphone, ipad-air, android, android-tablet, desktop, phones, tablets, main or high (all); chrome, firefox and the devices also with -low, or low; the four desktop browsers also with -beta, or beta; app-android-17, the Android app, app-ios-27 and app-ipad-27, the iOS app on an iPhone and an iPad, or apps, the three)" >&2
    exit 2
    ;;
esac
# An app's lane's platform, the iPad's the iPhone's to the build, the
# install and the lock; none for a browser's.
app_platform=
case $kind in
  app-android) app_platform=android ;;
  app-ios | app-ipad) app_platform=ios ;;
esac
site=$((5160 + n))
driver_port=$((9515 + n))
# WebDriverAgent's port on an iOS app's lane, which Appium starts on the
# Simulator (e2e/src/browser.rs): its default 8100 is the chrome lane's
# Mailpit.
wda_port=
if [[ $app_platform == ios ]]; then wda_port=$((8200 + n)); fi
# The lane's Mailpit: its SMTP the site sends to (config/e2e.yaml), its web
# side the tests read the mails from (e2e/src/mail.rs).
smtp=$((1100 + n))
web=$((8100 + n))
# An app's release build (E2E_APP_RELEASE=1, src-tauri/app-for.sh) keeps
# its files apart from its lane's debug run.
lane_name=$browser
if [[ -n $app_platform && ${E2E_APP_RELEASE:-} == 1 ]]; then
  lane_name+=-release
fi
lane="$e2e/$lane_name"
# The lane's boot, timed from here and said in its boot.txt (`watch_boots`,
# above): "booted" once its boot test passed, else "did not boot",
# whatever stopped it first, a port, Safari, its device, its driver.
booting=$SECONDS
mkdir -p "$lane"
# The last run's results too, so a lane stopped before its tests shows none.
rm -f "$lane/boot.txt" "$lane/boot-run.txt" "$lane/boot-run-again.txt" "$lane/boot-why.txt" "$lane/nextest.txt"
not_booted() {
  [[ -s $lane/boot.txt ]] || echo "did not boot $browser (target/e2e/$browser/run.txt)" >"$lane/boot.txt"
}
trap not_booted EXIT

# A driver a browser's update left behind, fetched as docs/prerequisites.md
# does: unzipped from `$1` into the folder `$2`, through a zip of the
# lane's own, so two lanes never share one.
fetch_driver() {
  local url=$1 into=$2 zip
  zip=$(mktemp -t driver)
  echo "fetching $url" >&2
  curl -fsSL "$url" -o "$zip" && mkdir -p "$into" && unzip -oq "$zip" -d "$into"
  local fetched=$?
  rm -f "$zip"
  return $fetched
}

# chromedriver for Chrome's major version `$1` into `$2`, from Google's
# Chrome for Testing.
fetch_chromedriver() {
  local version
  version=$(curl -fsSL https://googlechromelabs.github.io/chrome-for-testing/latest-versions-per-milestone.json |
    python3 -I -c 'import json, sys; print(json.load(sys.stdin)["milestones"][sys.argv[1]]["version"])' "$1") || return 1
  fetch_driver "https://storage.googleapis.com/chrome-for-testing-public/$version/mac-arm64/chromedriver-mac-arm64.zip" "$2"
}

# msedgedriver for Edge's version `$1` into `$2`, from Microsoft.
fetch_msedgedriver() {
  fetch_driver "https://msedgedriver.microsoft.com/$1/edgedriver_mac64_m1.zip" "$2"
}

case $kind in
  # The installed Chrome's driver, fetched anew where its major version
  # is not Chrome's.
  chrome)
    chromedriver=${CHROMEDRIVER:-$HOME/Library/Caches/chromedriver/chromedriver-mac-arm64/chromedriver}
    chrome_major=$("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --version 2>/dev/null | awk '{print $3}' | cut -d. -f1 || true)
    driver_major=$("$chromedriver" --version 2>/dev/null | awk '{print $2}' | cut -d. -f1 || true)
    if [[ -z ${CHROMEDRIVER:-} && -n $chrome_major && $driver_major != "$chrome_major" ]]; then
      fetch_chromedriver "$chrome_major" "$HOME/Library/Caches/chromedriver" || true
    fi
    driver=("$chromedriver" --port="$driver_port")
    ;;
  # The installed Edge's driver, one a major version, fetched where missing.
  edge)
    edge_version=$(defaults read "/Applications/Microsoft Edge.app/Contents/Info.plist" CFBundleShortVersionString 2>/dev/null || true)
    msedgedriver=$HOME/Library/Caches/msedgedriver/${edge_version%%.*}/msedgedriver
    if [[ -n $edge_version && ! -x $msedgedriver ]]; then
      fetch_msedgedriver "$edge_version" "${msedgedriver%/*}" || true
    fi
    driver=("$msedgedriver" --port="$driver_port")
    ;;
  firefox) driver=(geckodriver --port "$driver_port") ;;
  safari | iphone | ipad-air) driver=(safaridriver -p "$driver_port") ;;
  # The emulator's Chrome's own version, or its webview's for the app,
  # known once it has booted (`start_device`).
  android | android-tablet | app-android) driver=() ;;
  # Appium with its XCUITest driver (docs/prerequisites.md), on the
  # loopback alone.
  app-ios | app-ipad) driver=(appium server --address 127.0.0.1 --port "$driver_port") ;;
esac
# The low bar's desktop browsers, the binaries downloaded for them
# (docs/testing.md, "The Low Bar"), and Chrome's own driver of its
# version; geckodriver drives Firefox from 115, the installed one serves.
low_browsers=${E2E_LOW:-$HOME/Library/Caches/e2e-floor}
E2E_BINARY=
case $browser in
  chrome-low)
    E2E_BINARY="$low_browsers/chrome-124/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"
    driver=("$low_browsers/chromedriver-124/chromedriver-mac-arm64/chromedriver" --port="$driver_port")
    ;;
  firefox-low) E2E_BINARY="$low_browsers/firefox-128/Firefox.app/Contents/MacOS/firefox" ;;
esac
# The beta bar's: Chrome for Testing's highest chrome-<N> with its own
# chromedriver; Edge Beta with the msedgedriver of its major version, which
# its own updates outrun; Firefox Developer Edition through the installed
# geckodriver; Safari Technology Preview through its own safaridriver,
# which takes it by name, not by path.
beta_browsers=${E2E_BETA:-$HOME/Library/Caches/e2e-beta}
case $browser in
  chrome-beta)
    chrome_beta=$(find "$beta_browsers" -maxdepth 1 -name 'chrome-[0-9]*' 2>/dev/null | sort -t- -k2 -n | tail -1)
    E2E_BINARY="$chrome_beta/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing"
    driver=("$beta_browsers/chromedriver-${chrome_beta##*-}/chromedriver-mac-arm64/chromedriver" --port="$driver_port")
    if [[ -n $chrome_beta && ! -x ${driver[0]} ]]; then
      fetch_chromedriver "${chrome_beta##*-}" "$beta_browsers/chromedriver-${chrome_beta##*-}" || true
    fi
    ;;
  edge-beta)
    E2E_BINARY="/Applications/Microsoft Edge Beta.app/Contents/MacOS/Microsoft Edge Beta"
    edge_beta=$(defaults read "/Applications/Microsoft Edge Beta.app/Contents/Info.plist" CFBundleShortVersionString 2>/dev/null || true)
    driver=("$beta_browsers/msedgedriver-${edge_beta%%.*}/msedgedriver" --port="$driver_port")
    if [[ -n $edge_beta && ! -x ${driver[0]} ]]; then
      fetch_msedgedriver "$edge_beta" "$beta_browsers/msedgedriver-${edge_beta%%.*}" || true
    fi
    ;;
  firefox-beta) E2E_BINARY="/Applications/Firefox Developer Edition.app/Contents/MacOS/firefox" ;;
  safari-beta)
    E2E_BINARY="Safari Technology Preview"
    driver=("/Applications/Safari Technology Preview.app/Contents/MacOS/safaridriver" -p "$driver_port")
    ;;
esac
if [[ -n $E2E_BINARY && $browser != safari-beta && ! -x $E2E_BINARY ]]; then
  echo "no browser at $E2E_BINARY (docs/testing.md, The Low Bar, or docs/prerequisites.md, The beta bar)" >&2
  exit 1
fi
# The major version a desktop browser's binary says it is, `--version`'s
# first number ("Google Chrome for Testing 124.0.6367.207"), or nothing.
major_version() {
  local said
  said=$("$1" --version 2>/dev/null || true)
  [[ $said =~ \ ([0-9]+)\. ]] && echo "${BASH_REMATCH[1]}"
  return 0
}
# The low bar's desktop browsers at their floors, read from the binary
# itself: a folder named for one version can hold another.
case $browser in
  chrome-low | firefox-low)
    floor=124
    [[ $browser == firefox-low ]] && floor=128
    major=$(major_version "$E2E_BINARY")
    if [[ $major != "$floor" ]]; then
      echo "the low bar's $browser is ${major:-of no version}, not $floor (docs/testing.md, The Low Bar)" >&2
      exit 1
    fi
    ;;
esac
# A path, or a name on the PATH; an emulator's lane finds its own later.
if ((${#driver[@]})) && ! command -v "${driver[0]}" >/dev/null; then
  echo "no driver at ${driver[0]} (docs/prerequisites.md)" >&2
  exit 1
fi
export E2E_BINARY

# The devices.
android_sdk=${ANDROID_SDK_ROOT:-/opt/homebrew/share/android-commandlinetools}
adb="$android_sdk/platform-tools/adb"
case $browser in
  iphone) device_name=${E2E_IPHONE:-iPhone 18 Pro} ;;
  # Upright, as a Simulator boots: 820 pixels, the middle layout.
  ipad-air) device_name=${E2E_IPAD_AIR:-iPad Air 11-inch (M4)} ;;
  android) avd=${E2E_AVD_PHONE:-android-phone} emulator_port=5560 ;;
  android-tablet) avd=${E2E_AVD_TABLET:-android-tablet} emulator_port=5562 ;;
  # The low bar's: the devices iOS 17.5 came with, the iPad Air upright as
  # the top bar's; the Android 15 image's emulators, its Chrome 124.
  iphone-low) device_name=${E2E_IPHONE_LOW:-iPhone 15} ;;
  ipad-air-low) device_name=${E2E_IPAD_AIR_LOW:-iPad Air 11-inch (M2)} ;;
  android-low) avd=${E2E_AVD_PHONE_LOW:-android-phone-low} emulator_port=5564 ;;
  android-tablet-low) avd=${E2E_AVD_TABLET_LOW:-android-tablet-low} emulator_port=5566 ;;
  # The Play image's, as links.sh's: `android-phone` stays the browser
  # lane's, the two side by side.
  app-android-17) avd=${E2E_AVD_APP:-android-phone-full} emulator_port=5570 ;;
  # A Simulator of its own, the `iphone` lane's beside it.
  app-ios-27) device_name=${E2E_IPHONE_APP:-iPhone 18 Pro Max} ;;
  # An iPad of its own, upright, the universal app in the iPad's layout.
  app-ipad-27) device_name=${E2E_IPAD_APP:-iPad Pro 11-inch (M5)} ;;
esac
device=
# The app's id, Android's package and the iOS bundle id
# (src-tauri/tauri.conf.json), which the apps' lanes' drivers attach to or
# start (e2e/src/browser.rs) and adb starts.
app_id=$(python3 -I -c 'import json, sys; print(json.load(open(sys.argv[1]))["identifier"])' "$root/src-tauri/tauri.conf.json")

# The app built for the lane's site on `platform` (src-tauri/app-for.sh),
# its path printed. The build runs as a process of the lane's own, its id in
# the lane's `app-build.pid`, so a lane stopped mid-build stops it too
# (`stop`), never leaving it to write into the next lane's build.
built() {
  "$root/src-tauri/app-for.sh" "$1" "http://localhost:$site" >"$lane/app-path.txt" &
  echo "$!" >"$lane/app-build.pid"
  # Its status returned by hand: inside the caller's `$(…) ||`, errexit is
  # off, and a failed build would read as built.
  local status=0
  wait "$!" || status=$?
  rm -f "$lane/app-build.pid"
  ((status == 0)) || return "$status"
  cat "$lane/app-path.txt"
}

# The app started twice before the tests, as a person's update and a new
# phone's first launch: over the last green build kept here, then fresh,
# each watched 10 s, what came of it a line in the lane's started.txt,
# which the lane's own test reads (e2e/tests/app.rs, app_ios.rs,
# `the_app_starts_over_its_last_build_and_fresh`; as an islands app on this
# stack, 2026-11-14). The build is kept where the lane ends green, under
# the lane's own name.
kept="$e2e/kept/$kind"
built_app=
started() {
  echo "$1" >>"$lane/started.txt"
}

# The iOS app installed, five tries: just after its boot the Simulator's
# service once answered "(ipc/mig) server died" (an islands app on this
# stack, 2026-11-07).
ios_install() {
  local try said
  for try in 1 2 3 4 5; do
    said=$(xcrun simctl install "$device" "$1" 2>&1) && return 0
    if ((try == 5)); then
      echo "the iOS app would not install on $device_name: $(tail -1 <<<"$said")" >&2
      exit 1
    fi
    sleep 5
  done
}

# The iOS app launched and watched for 10 s, then ended; `1` says which
# start. A crash report of its own since the launch, or no process left.
ios_watch() {
  local what=$1 exe mark="$lane/started.mark" crash running
  exe=$(/usr/libexec/PlistBuddy -c 'Print CFBundleExecutable' "$built_app/Info.plist")
  touch "$mark"
  xcrun simctl launch "$device" "$app_id" >/dev/null 2>&1 || true
  sleep 10
  crash=$(find "$HOME/Library/Logs/DiagnosticReports" -newer "$mark" -name "$exe*" 2>/dev/null | head -1 || true)
  running=$(xcrun simctl spawn "$device" launchctl list 2>/dev/null |
    awk -v id="UIKitApplication:$app_id" 'index($3, id) == 1 && $1 ~ /^[0-9]+$/ { print $1 }' || true)
  if [[ -n $crash ]]; then
    started "$what: crashed ($crash)"
  elif [[ -z $running ]]; then
    started "$what: did not stay up"
  else
    started "$what: started"
  fi
  xcrun simctl terminate "$device" "$app_id" 2>/dev/null || true
}

# The iOS app over the last green build, then fresh, its data gone between.
ios_start_over() {
  xcrun simctl uninstall "$device" "$app_id" 2>/dev/null || true
  local earlier
  earlier=$(find "$kept" -maxdepth 1 -name '*.app' 2>/dev/null | head -1 || true)
  if [[ -n $earlier ]]; then
    ios_install "$earlier"
    ios_watch "the last green build"
    ios_install "$built_app"
    ios_watch "over the last green build"
    xcrun simctl uninstall "$device" "$app_id" 2>/dev/null || true
  else
    started "the last green build: none kept yet"
  fi
  ios_install "$built_app"
  ios_watch "fresh install"
}

# The Android app's processes' ids just before and after its last install
# (`android_install`).
pids_before_install=
pids_after_install=

# The Android app's processes' ids, as `pidof` says them; empty where none
# runs.
android_pids() {
  "$adb" -s "$device" shell pidof "$app_id" 2>/dev/null | tr -d '\r' || true
}

# The process a crash buffer's line `1` names ("pid 1234 (…)", "pid: 1234,",
# "PID: 1234"); empty where it names none.
crash_pid() {
  local named='(^|[^A-Za-z])(pid|PID):? ([0-9]+)'
  if [[ $1 =~ $named ]]; then
    echo "${BASH_REMATCH[3]}"
  fi
}

# Android's own start after an install that ended the app running, waited
# for before the lane's (`1` says which start): an update ends the app in
# front and Android may start its activity again itself, and a start beside
# it made a second MainActivity, the first ended with the process (an
# islands app on this stack, 2026-11-19). Up to 5 s for the app's activity
# resumed.
android_own_start() {
  local said until=$((SECONDS + 5))
  [[ -n $pids_before_install ]] || return 0
  while ((SECONDS < until)); do
    # Read whole, never piped into `grep -q`, whose closed pipe could end
    # adb under pipefail.
    said=$("$adb" -s "$device" shell dumpsys activity activities 2>/dev/null || true)
    if grep -q "ResumedActivity.*$app_id/" <<<"$said"; then
      started "Android started the app again itself after the install ($1), the lane's start waited for it"
      return 0
    fi
    sleep 0.25
  done
}

# The Android app installed over what is there, five tries: a fresh
# emulator's package service answers late.
android_install() {
  local try said
  pids_before_install=$(android_pids)
  for try in 1 2 3 4 5; do
    if said=$("$adb" -s "$device" install -r "$1" 2>&1); then
      pids_after_install=$(android_pids)
      return 0
    fi
    if ((try == 5)); then
      echo "the app would not install on $avd: $(tail -1 <<<"$said")" >&2
      exit 1
    fi
    sleep 5
  done
}

# The Android app launched and watched for 10 s, its crashes read from the
# crash buffer (a native one, the Rust library's abort, too); `1` says which
# start. A crash is the start's unless its line names a process that ran
# before the install, which the install ended: said on a line of its own,
# never charged to the start. The start stays up while a process it made
# runs 10 s on. Whatever went wrong keeps the crash buffer and the
# processes' ids in why-<start>.txt.
android_watch() {
  local what=$1 slug=${1// /-} before after now crashes line pid
  local earlier=" $pids_before_install " made='' stayed='' charged='' theirs=''
  "$adb" -s "$device" logcat -b crash -c 2>/dev/null || true
  android_own_start "$what"
  before=$(android_pids)
  "$adb" -s "$device" shell am start -W -n "$app_id/.MainActivity" >/dev/null
  after=$(android_pids)
  for pid in $after; do
    [[ $earlier == *" $pid "* ]] || made+="$pid "
  done
  sleep 10
  now=$(android_pids)
  for pid in $made; do
    [[ " $now " == *" $pid "* ]] && stayed+="$pid "
  done
  # No process to follow (it ended before `pidof`): any of the app's.
  [[ -z $made ]] && stayed=$now
  # Read whole first (`android_own_start`).
  crashes=$("$adb" -s "$device" logcat -b crash -d 2>/dev/null || true)
  while IFS= read -r line; do
    [[ $line == *"$app_id"* ]] || continue
    pid=$(crash_pid "$line")
    if [[ -n $pid && $earlier == *" $pid "* ]]; then
      [[ -n $theirs ]] || theirs=$line
    elif [[ -z $charged ]]; then
      charged=$line
    fi
  done <<<"$crashes"
  local ids="before the install: ${pids_before_install:-none}; after it: ${pids_after_install:-none}; before the start: ${before:-none}; after it: ${after:-none}; 10 s on: ${now:-none}"
  if [[ -n $theirs ]]; then
    started "an earlier process's crash, not the start's ($what): $theirs"
  fi
  if [[ -n $charged ]]; then
    started "$what: crashed ($charged; why-$slug.txt)"
  elif [[ -z $stayed ]]; then
    started "$what: did not stay up ($ids; why-$slug.txt)"
  else
    started "$what: started"
  fi
  if [[ -n $theirs || -n $charged || -z $stayed ]]; then
    printf '%s\n\n%s\n' "$ids" "$crashes" >"$lane/why-$slug.txt"
  fi
}

# A process and every process under it, stopped.
stop_tree() {
  local child
  for child in $(pgrep -P "$1" 2>/dev/null || true); do
    stop_tree "$child"
  done
  kill -TERM "$1" 2>/dev/null || true
}

# Boot the lane's device and set `device` to its id, the Simulator's UDID or
# the emulator's adb serial; for Android, the chromedriver of its Chrome's
# version (`CHROMEDRIVER_ANDROID` to name another).
start_device() {
  case $kind in
    iphone | ipad-air | app-ios | app-ipad)
      # The iOS app built for the lane's site first, while nothing waits on
      # it (src-tauri/app-for.sh, a few minutes; its log in src-tauri/target),
      # installed once the Simulator is up, started by the session.
      local app_bundle=
      if [[ $app_platform == ios ]]; then
        app_bundle=$(built ios) || {
          echo "the iOS app's build failed (src-tauri/target/app-build-ios.log)" >&2
          exit 1
        }
      fi
      local runtime=${E2E_IOS:-27.2}
      [[ $browser == *-low ]] && runtime=${E2E_IOS_LOW:-17.5}
      [[ $app_platform == ios ]] && runtime=${E2E_IOS:-${app_systems[$kind]}}
      device=$(xcrun simctl list devices -j | python3 -I -c '
import json, sys
runtime, name = sys.argv[1], sys.argv[2]
key = "com.apple.CoreSimulator.SimRuntime.iOS-" + runtime.replace(".", "-")
found = [d["udid"] for d in json.load(sys.stdin)["devices"].get(key, []) if d["name"] == name and d["isAvailable"]]
print(found[0] if found else "")' "$runtime" "$device_name")
      if [[ -z $device ]]; then
        echo "no $device_name on the iOS $runtime Simulator (docs/prerequisites.md, the devices)" >&2
        exit 1
      fi
      local said
      said=$(xcrun simctl boot "$device" 2>&1) || true
      # Booted within three minutes, like an emulator, or the lane stops.
      if ! said+=$(in_time 180 xcrun simctl bootstatus "$device" -b 2>&1); then
        # Once more after the Simulator service starts afresh, and only when
        # the boot's own words say the runtime is not there (SimError 401,
        # "runtime profile not found"): after a Mac's restart the service
        # can come up before the iOS image is mounted. Any other failure (a
        # slow first boot) fails this lane alone, as a restart would disturb
        # the iOS lanes beside it.
        if [[ $said != *"code=401"* && $said != *"runtime profile not found"* ]]; then
          echo "the $device_name Simulator did not boot: $(tail -3 <<<"$said")" >&2
          exit 1
        fi
        echo "the $device_name Simulator did not boot, its runtime not found; the Simulator service restarted, booting again" >&2
        killall -9 com.apple.CoreSimulator.CoreSimulatorService 2>/dev/null || true
        sleep 3
        xcrun simctl boot "$device" 2>/dev/null || true
        if ! in_time 180 xcrun simctl bootstatus "$device" -b >/dev/null 2>&1; then
          echo "the $device_name Simulator did not boot" >&2
          exit 1
        fi
      fi
      # Started over the last green build, then fresh, its data gone first
      # (`ios_start_over`); the session starts it again for the tests.
      if [[ -n $app_bundle ]]; then
        built_app=$app_bundle
        ios_start_over
      fi
      ;;
    android | android-tablet | app-android)
      if [[ ! -d $HOME/.android/avd/$avd.avd ]]; then
        echo "no Android emulator $avd (docs/prerequisites.md, the devices)" >&2
        exit 1
      fi
      device=emulator-$emulator_port
      # The app built for the lane's site first, while nothing waits on it
      # (src-tauri/app-for.sh, 2 to 3 minutes; its log in src-tauri/target).
      local apk='' gpu=${E2E_EMULATOR_GPU:-host}
      if [[ $kind == app-android ]]; then
        apk=$(built android) || {
          echo "the app's build failed (src-tauri/target/app-build-android.log)" >&2
          exit 1
        }
        # In software: on the Mac's GPU with no window the app's webview
        # found no OpenGL ES context and the app died at its first page
        # ("Chrome runs only on top of OpenGL ES", an islands app on this
        # stack, 2026-11-06), where the browser lanes' Chrome draws there.
        gpu=${E2E_EMULATOR_GPU:-swiftshader_indirect}
      fi
      # Emulator 37.2.13 crashed every lane in its own OpenGL layer
      # (`libgfxstream_backend`, an islands app on this stack, 2026-10-30),
      # on the GPU and in software alike; 37.2.12 holds. Refused before it
      # starts rather than lost mid-lane.
      local emulator_version
      emulator_version=$("$android_sdk/emulator/emulator" -version 2>/dev/null | grep -m1 -oE 'version [0-9.]+' | cut -d' ' -f2 || true)
      if [[ $emulator_version == 37.2.13* ]]; then
        echo "emulator $emulator_version crashes in its OpenGL layer: back to 37.2.12 (docs/prerequisites.md, the devices)" >&2
        exit 1
      fi
      # The adb server started again under the limit above where no device
      # is on it: a server a shell at 256 started keeps 256 for good (adb
      # never raises it). With a device on it, another lane's emulator or
      # a phone on USB (`cargo tauri android dev`, its `adb reverse`), it
      # stays.
      if "$adb" devices 2>/dev/null | grep -qE $'\t(device|offline|unauthorized)$'; then
        echo "the adb server kept as found, a device on it" >&2
      else
        "$adb" kill-server >/dev/null 2>&1 || true
        "$adb" start-server >/dev/null 2>&1 || true
      fi
      # With no window, on the Mac's GPU (`-gpu host`): `auto` drew in
      # software, on the cores the tests need. `E2E_EMULATOR_GPU` names
      # another drawing for a probe (`swiftshader_indirect`, in software).
      # Its Vulkan off, Android's Chrome drawing through OpenGL ES: through
      # Vulkan, MoltenVK crashed the emulator mid-lane now and then
      # (`emulator_crash` below). A cold boot (`-no-snapshot`): resumed from
      # the state the lane before left, Chrome came back on the day before's
      # clock and lost its connection.
      "$android_sdk/emulator/emulator" -avd "$avd" -port "$emulator_port" \
        -no-window -no-audio -no-boot-anim -no-snapshot -gpu "$gpu" -feature -Vulkan >"$lane/emulator.log" 2>&1 &
      emulator_pid=$!
      pids+=($!)
      local waited=0
      until [[ $("$adb" -s "$device" shell getprop sys.boot_completed 2>/dev/null | tr -d '\r') == 1 ]]; do
        # Gone, or not up in three minutes: an emulator that exits at once
        # (its AVD already running for another lane) is not waited for.
        if ((waited >= 180)) || ! kill -0 "$emulator_pid" 2>/dev/null; then
          echo "the $avd emulator did not boot; $lane/emulator.log:" >&2
          tail -20 "$lane/emulator.log" >&2
          exit 1
        fi
        sleep 2
        waited=$((waited + 2))
      done
      # The emulator's localhost is its own: the lane's port reversed to
      # the Mac's, so its Chrome reaches the site at the same address.
      "$adb" -s "$device" reverse "tcp:$site" "tcp:$site" >/dev/null
      # Chrome's version, or the webview's, whose Chromium the app's driver
      # must match.
      local engine=com.android.chrome
      [[ $kind == app-android ]] && engine=com.google.android.webview
      local chrome
      chrome=$("$adb" -s "$device" shell dumpsys package "$engine" | grep -m1 -o 'versionName=[0-9]*' | cut -d= -f2)
      # The top bar's Chrome as new as the Play Store makes it, then held for
      # the run, so it never moves under a running lane and strands its
      # driver: the Play Store on, Chrome watched until its version holds
      # 30 s (90 s at most), the Play Store off until the next boot. The low
      # bar's stays off (docs/testing.md, The Low Bar).
      if [[ $browser != *-low ]]; then
        "$adb" -s "$device" shell pm enable com.android.vending >/dev/null 2>&1 || true
        local held=0 watched=0 now
        while ((held < 30 && watched < 90)); do
          sleep 5
          watched=$((watched + 5))
          now=$("$adb" -s "$device" shell dumpsys package "$engine" | grep -m1 -o 'versionName=[0-9]*' | cut -d= -f2 || true)
          if [[ -z $now ]]; then
            held=0
          elif [[ $now == "$chrome" ]]; then
            held=$((held + 5))
          else
            echo "$avd's $engine moved from $chrome to $now as it booted" >&2
            chrome=$now
            held=0
          fi
        done
        "$adb" -s "$device" shell pm disable-user --user 0 com.android.vending >/dev/null 2>&1 || true
      fi
      if [[ $kind == app-android ]]; then
        # A fresh boot says it is done a moment before its package manager
        # takes an install (devices.sh's lesson): its answer waited for,
        # each install tried five times. The app taken off first: one signed
        # by another Mac's debug key refuses an install over it, and every
        # run starts with the app's data fresh. Started over the last green
        # build, then fresh (`android_watch`), left on its start page, which
        # waits for the site.
        for _ in $(seq 1 30); do
          "$adb" -s "$device" shell pm path android 2>/dev/null | grep -q '^package:' && break
          sleep 2
        done
        built_app=$apk
        "$adb" -s "$device" uninstall "$app_id" >/dev/null 2>&1 || true
        local earlier
        earlier=$(find "$kept" -maxdepth 1 -name '*.apk' 2>/dev/null | head -1 || true)
        if [[ -n $earlier ]]; then
          android_install "$earlier"
          android_watch "the last green build"
          android_install "$apk"
          android_watch "over the last green build"
          "$adb" -s "$device" uninstall "$app_id" >/dev/null 2>&1 || true
        else
          started "the last green build: none kept yet"
        fi
        android_install "$apk"
        "$adb" -s "$device" shell svc power stayon true
        android_watch "fresh install"
      fi
      # The low bar's Chrome is the image's own 124, the Play Store off: on
      # 2026-10-29 it had moved both low emulators to 156, and the lanes ran
      # on 156's driver without a word (docs/testing.md, The Low Bar).
      if [[ $browser == *-low && $chrome != "${E2E_ANDROID_LOW_CHROME:-124}" ]]; then
        echo "the low bar's Chrome is $chrome on $avd, not ${E2E_ANDROID_LOW_CHROME:-124} (docs/testing.md, The Low Bar)" >&2
        exit 1
      fi
      local chromedriver=${CHROMEDRIVER_ANDROID:-$HOME/Library/Caches/chromedriver-android/$chrome/chromedriver-mac-arm64/chromedriver}
      # A new Chrome brings its own driver, fetched as docs/prerequisites.md does.
      if [[ ! -x $chromedriver && -z ${CHROMEDRIVER_ANDROID:-} ]]; then
        fetch_chromedriver "$chrome" "$HOME/Library/Caches/chromedriver-android/$chrome" || true
      fi
      if [[ ! -x $chromedriver ]]; then
        echo "chromedriver $chrome for the emulator's $engine is missing: $chromedriver (docs/prerequisites.md, the devices)" >&2
        exit 1
      fi
      driver=("$chromedriver" --port="$driver_port")
      ;;
  esac
}

# The lane's emulator crashed during the run: said with the crash's top
# frame and its report, so a lane that lost its sessions says why. macOS's
# report (~/Library/Logs/DiagnosticReports/qemu-system-*.ips, newer than
# the lane's start mark) names the process and its parent, so another
# Android lane's crash beside it is not taken for this one's.
emulator_pid=
emulator_crash() {
  [[ -n $emulator_pid ]] || return 0
  find "$HOME/Library/Logs/DiagnosticReports" -name 'qemu-system-*.ips' -newer "$lane/started" 2>/dev/null |
    python3 -I -c '
import json, sys
pid = int(sys.argv[1])
for path in sys.stdin.read().split():
    try:
        report = json.loads(open(path).read().split("\n", 1)[1])
    except (OSError, ValueError, IndexError):
        continue
    if pid not in (report.get("pid"), report.get("parentPid")):
        continue
    frames = [t for t in report.get("threads", []) if t.get("triggered")]
    top = frames[0]["frames"][0].get("symbol", "?") if frames and frames[0].get("frames") else "?"
    print(f"the emulator crashed: {top} ({path})")' "$emulator_pid"
}

# What a Simulator lane saw when its boot test failed, into its
# boot-why.txt: the Simulator's state, what safaridriver and Apple's
# WebDriver service logged (safaridriver writes nothing to driver.log), and
# the crash and fault reports written since the lane began.
ios_boot_why() {
  {
    echo "== the $device_name Simulator"
    xcrun simctl list devices | grep -F "$device" || echo "$device not listed"
    echo
    echo "== safaridriver and WebDriver in the system log, the last 5 minutes"
    log show --last 5m --style compact \
      --predicate 'process == "safaridriver" OR process CONTAINS "WebDriver" OR subsystem CONTAINS "WebDriver"' \
      2>/dev/null | tail -60
    echo
    echo "== crash and fault reports since the lane began"
    find "$HOME/Library/Logs/DiagnosticReports" -newer "$lane/started" \( -name '*WebDriver*' \
      -o -name '*safaridriver*' -o -name '*Simulator*' -o -name 'launchd_sim*' -o -name 'MobileSafari*' \) 2>/dev/null
  } >"$lane/boot-why.txt" 2>&1
}

# Shut the lane's device down.
stop_device() {
  case $kind in
    iphone | ipad-air) [[ -n $device ]] && xcrun simctl shutdown "$device" 2>/dev/null || true ;;
    # WebDriverAgent, which Appium keeps between sessions and leaves behind
    # when it stops, ended before its Simulator, and waited for: left, it
    # held the Simulator up after the lane, and ending as the Simulator went
    # down, it booted it again (the first run, 2026-12-02).
    app-ios | app-ipad)
      [[ -n $device ]] || return 0
      local wda="xcodebuild .*-destination id=$device .*APPIUM_XCODEBUILD_WDA_MARKER"
      pkill -f "$wda" 2>/dev/null || true
      for _ in {1..20}; do
        pgrep -f "$wda" >/dev/null || break
        sleep 0.5
      done
      xcrun simctl shutdown "$device" 2>/dev/null || true
      ;;
    # The emulator asked to stop within 20 s, then left to `stop`, which
    # ends it by its own process: an `emu kill` that hung held the Mac's
    # one adb server for an hour, and the lanes beside it lost their
    # devices, adb's connection reset under chromedriver (an islands app on
    # this stack, 2026-10-30).
    android | android-tablet | app-android)
      [[ -n $device ]] || return 0
      "$adb" -s "$device" emu kill >/dev/null 2>&1 &
      local asking=$!
      for _ in {1..20}; do
        kill -0 "$asking" 2>/dev/null || break
        sleep 1
      done
      kill "$asking" 2>/dev/null || true
      wait "$asking" 2>/dev/null || true
      ;;
  esac
}

# safaridriver's session waits for good behind an open Safari's windows: the
# run asks for Safari to be quit rather than closing someone's windows. The
# beta lane's Safari is Safari Technology Preview, an app of its own.
safari_app=
case $browser in
  safari) safari_app=Safari ;;
  safari-beta) safari_app="Safari Technology Preview" ;;
esac
if [[ -n $safari_app ]] && pgrep -xq "$safari_app"; then
  echo "$safari_app is open: quit it first (its windows hold up the test session)" >&2
  exit 1
fi

ports_free "$site" "$driver_port" "$smtp" "$web" ${wda_port:+"$wda_port"}

if [[ -z ${E2E_BUILT:-} ]]; then
  build
  # The boot timed from here, not counting the build.
  booting=$SECONDS
fi

# A fresh lane: the pages a failed test left, the skipped tests, the
# broken lane's mark, its counts and the tests it never ran, and the
# engine (e2e/src/session.rs), one run's never stopping or naming the
# next's; its database is `start_site`'s. The start mark: the reports newer
# than it are this lane's.
rm -f "$lane/skipped.txt" "$lane/no-session" "$lane/session-failures" "$lane/hung-sessions" \
  "$lane/not-run.txt" "$lane/engine.txt" "$lane/started.txt" "$lane"/why-*.txt
rm -rf "$lane/failures"
touch "$lane/started"

app_lock=
# The lane's tests running (`boot_test`, the run below): in the background
# with their pid kept, so a lane stopped by TERM ends them too; a
# foreground child gets no signal and would run on into the lane's folder.
tests_pid=
driver_pid=
stop() {
  [[ -z $tests_pid ]] || stop_tree "$tests_pid"
  # The driver with the browser it started: the driver alone ended, a
  # session the stopped tests left open kept its browser running.
  [[ -z $driver_pid ]] || stop_tree "$driver_pid"
  # An app's build the lane started, stopped before its lock goes.
  if [[ -f $lane/app-build.pid ]]; then
    stop_tree "$(cat "$lane/app-build.pid")"
    rm -f "$lane/app-build.pid"
  fi
  stop_device
  [[ -z $app_lock ]] || rmdir "$app_lock" 2>/dev/null || true
  stop_site
  # Safari stays open after the driver's sessions; it was closed when the
  # run began (above), so the one open now is the run's own. Quit as an app
  # would be, which a driven Safari can ignore, then ended.
  if [[ -n $safari_app ]]; then
    osascript -e "quit app \"$safari_app\"" 2>/dev/null || true
    sleep 1
    pkill -x "$safari_app" 2>/dev/null || true
  fi
  # This trap took `not_booted`'s place.
  not_booted
}
trap stop EXIT

# One app lane of a platform at a time: a platform's lanes build into the
# same folders (src-tauri/app-for.sh).
if [[ -n $app_platform ]]; then
  if mkdir "$e2e/app-$app_platform.lock" 2>/dev/null; then
    app_lock="$e2e/app-$app_platform.lock"
  else
    echo "no second $app_platform app lane beside another: $e2e/app-$app_platform.lock is held (a run still going, or one that died left it: rmdir it)" >&2
    exit 1
  fi
fi

start_site
start_device
"${driver[@]}" >"$lane/driver.log" 2>&1 &
driver_pid=$!
pids+=($!)
wait_up

export E2E_BROWSER=$browser E2E_BASE="http://localhost:$site" E2E_DRIVER="http://localhost:$driver_port" \
  E2E_DIR=$lane E2E_DEVICE=$device E2E_ADB=$adb E2E_APP=$app_id \
  E2E_MAILPIT="http://localhost:$web" E2E_WDA_PORT=$wda_port

# The boot test alone (e2e/tests/boot.rs), its output into `$1`, nextest's
# flags after it (`--retries 0`).
boot_test() {
  local out=$1
  shift
  cargo nextest run --manifest-path e2e/Cargo.toml --profile "$browser" "$@" \
    -E 'test(=boot::the_lane_opens_its_home_page)' >"$lane/$out" 2>&1 &
  tests_pid=$!
  wait "$tests_pid"
}

# The Simulator and its driver started afresh: the driver stopped, the
# Simulator shut down and booted again (`start_device`), a new driver on
# the same port, both waited for. A driver that answered its status and
# then never the first session's request did the same on nextest's own
# second try, which reuses both.
restart_ios_lane() {
  kill "$driver_pid" 2>/dev/null || true
  wait "$driver_pid" 2>/dev/null || true
  # Its port free before the new one takes it, ten seconds at most.
  local waited=0
  while lsof -nP -iTCP:"$driver_port" -sTCP:LISTEN >/dev/null 2>&1 && ((waited < 10)); do
    sleep 1
    waited=$((waited + 1))
  done
  xcrun simctl shutdown "$device" 2>/dev/null || true
  start_device
  "${driver[@]}" >>"$lane/driver.log" 2>&1 &
  driver_pid=$!
  pids+=($!)
  wait_up
}

# The boot first, alone: a session and the home page, or the lane stops
# here with why, rather than every test failing on it. A Safari Simulator
# lane (iphone, ipad-air) tries once, then once more with the
# Simulator and its driver started afresh, what it saw kept in its
# boot-why.txt (`ios_boot_why`); every other lane, the iOS app's included,
# takes nextest's own second try.
case $kind in
  iphone | ipad-air)
    if boot_test boot-run.txt --retries 0; then
      booted=yes
    else
      ios_boot_why
      echo "the $browser lane's first session failed: the Simulator and its driver started afresh, the boot tried again (target/e2e/$browser/boot-why.txt)" >&2
      restart_ios_lane
      boot_test boot-run-again.txt && booted="yes, after a restart" || booted=
    fi
    ;;
  *) boot_test boot-run.txt && booted=yes || booted= ;;
esac
if [[ $booted == yes ]]; then
  echo "booted $browser in $((SECONDS - booting)) s" | tee "$lane/boot.txt"
elif [[ -n $booted ]]; then
  echo "booted $browser in $((SECONDS - booting)) s, after a restart (target/e2e/$browser/boot-why.txt)" | tee "$lane/boot.txt"
else
  last=boot-run.txt
  [[ -s $lane/boot-run-again.txt ]] && last=boot-run-again.txt
  why=$(grep -A1 -m1 'panicked at' "$lane/$last" | tail -1 | sed -E 's/^ +//' | cut -c1-200 || true)
  more=
  [[ -s $lane/boot-why.txt ]] && more=" (target/e2e/$browser/boot-why.txt)"
  echo "did not boot $browser: ${why:-see target/e2e/$browser/$last}$more" | tee "$lane/boot.txt" >&2
  exit 1
fi

# The tests, the boot not again where no arguments were given. Given any,
# it runs once more: nextest joins several `-E` with "or", so "not the
# boot" can't be added beside a filter of the caller's. An app's lane runs
# its app's tests alone, every other lane all but the apps'
# (e2e/tests/app.rs, app_ios.rs, which skip there anyway).
own=
case $app_platform in
  android) own='test(/^app::/)' ;;
  ios) own='test(/^app_ios::/)' ;;
esac
# An app's release build runs what R8 or a store's build could break: its
# starts, the site from the start page, another site's link through the
# opener, and on Android the in-page scripts' JNI call (the bars' room, the
# bold text), the renderer's guard and Back (proguard-rules.pro).
release_tests='the_app_starts_over_its_last_build_and_fresh|the_app_opens_the_site_from_its_start_page'
android_release_tests='another_sites_link_goes_to_the_system_and_the_app_stays|the_page_stays_clear_of_the_bars|a_bold_text_change_keeps_the_page|the_app_survives_its_renderers_crash|back_goes_to_the_page_before_then_the_app_to_the_background'
ios_release_tests='another_sites_link_goes_to_safari_and_the_app_stays'
filter=()
if (($# == 0)) && [[ $lane_name == *-release ]]; then
  case $app_platform in
    android) filter=(-E "test(/^app::(${release_tests}|${android_release_tests})\$/)") ;;
    ios) filter=(-E "test(/^app_ios::(${release_tests}|${ios_release_tests})\$/)") ;;
  esac
elif (($# == 0)); then
  if [[ -n $own ]]; then
    filter=(-E "$own")
  else
    filter=(-E 'not test(/^boot::/) and not test(/^app::/) and not test(/^app_ios::/)')
  fi
elif [[ -n $own ]]; then
  # A caller's filter on an app's lane narrowed to that app's own tests:
  # the browsers' tests ran inside the app, where no second tab or page
  # header of the site's stands. Each filterset gets the app's prefix; a
  # name alone gets it as a filterset of its own, which nextest ANDs with
  # the names.
  given=()
  narrowed=
  while (($#)); do
    case $1 in
      -E | --filterset)
        if (($# >= 2)); then
          given+=("$1" "($2) and $own")
          narrowed=1
          shift 2
          continue
        fi
        ;;
      --filterset=*)
        given+=("--filterset=(${1#--filterset=}) and $own")
        narrowed=1
        shift
        continue
        ;;
      -E=*)
        given+=("-E=(${1#-E=}) and $own")
        narrowed=1
        shift
        continue
        ;;
    esac
    given+=("$1")
    shift
  done
  set -- "${given[@]}"
  [[ -n $narrowed ]] || filter=(-E "$own")
fi
(cargo nextest run --manifest-path e2e/Cargo.toml --profile "$browser" "${filter[@]}" "$@" 2>&1 |
  tee "$lane/nextest.txt") &
tests_pid=$!
wait "$tests_pid" || failed=1
emulator_crash

# The tests that don't apply to this browser, and why.
if [[ -s $lane/skipped.txt ]]; then
  echo
  echo "Skipped, $(sort -u "$lane/skipped.txt" | wc -l | tr -d ' ') ($lane/skipped.txt):"
  sort -u "$lane/skipped.txt"
fi
echo
summary "$lane_name" "$lane/nextest.txt"

# An app's starts judged here as well as by its test, which a filtered run
# leaves out: the new build's own two, over the kept one and fresh. A kept
# build that no longer starts itself is said and dropped, never held
# against the new one, the next green run keeping its own.
if [[ -n $built_app ]]; then
  if grep -qE '^(over the last green build|fresh install): (crashed|did not stay up)' "$lane/started.txt" 2>/dev/null ||
    ! grep -qx 'fresh install: started' "$lane/started.txt" 2>/dev/null; then
    echo "   STARTS: the app crashed or went away ($lane/started.txt):"
    sed 's/^/     /' "$lane/started.txt" 2>/dev/null || true
    failed=1
  fi
  if grep -qE '^the last green build: (crashed|did not stay up)' "$lane/started.txt" 2>/dev/null; then
    echo "   the kept build no longer starts; dropped: $kept"
    rm -rf "$kept"
  fi
fi

# An app's lane green, all its tests run: its build kept, the next run's
# start over it (above). A filtered run and a release build keep nothing: a
# dozen tests are no green build.
if [[ -n $built_app && ${failed:-0} == 0 && $# == 0 && $lane_name == "$browser" ]]; then
  rm -rf "$kept" && mkdir -p "$kept" && cp -R "$built_app" "$kept/"
fi
exit "${failed:-0}"
