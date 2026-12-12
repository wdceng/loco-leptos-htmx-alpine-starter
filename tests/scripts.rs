//! The hand-written scripts' own rules, run: `e2e/run.sh`'s refusal of a
//! lane it doesn't know, off its floor, beside an open Safari, on a taken
//! port or a running scan, a full run's two halves, every bar's lanes once,
//! an app lane's lock, a lane's summary, an emulator's crash, and
//! `e2e/full.sh`'s lines to the
//! results log, and `security/scan.sh`'s refusals, ports, buckets and
//! verdicts, read by running the scripts' own lines in bash. Nothing
//! here starts a site, a browser or a device: a script that is run is a
//! copy in a folder of its own, its lanes stand-ins. As an islands app on
//! this stack tests its own.

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::OnceLock,
    time::{Duration, SystemTime},
};

/// A bash 4.4 or newer, as the scripts need (Homebrew's on the Macs): the
/// first of the usual places that is one.
fn bash() -> &'static str {
    static FOUND: OnceLock<&'static str> = OnceLock::new();
    FOUND.get_or_init(|| {
        [
            "/opt/homebrew/bin/bash",
            "/usr/local/bin/bash",
            "/usr/bin/bash",
            "bash",
        ]
        .into_iter()
        .find(|candidate| {
            Command::new(candidate)
                .args(["-c", "((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] >= 404))"])
                .status()
                .is_ok_and(|status| status.success())
        })
        .expect("a bash 4.4 or newer (Homebrew's, docs/prerequisites.md)")
    })
}

fn read(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The text of the shell function `name` in `path`: its first line
/// `name() {` through the first line that is `}` alone.
fn function(path: &str, name: &str) -> String {
    let text = read(path);
    let opening = format!("{name}() {{");
    let mut body = String::new();
    for line in text.lines().skip_while(|line| *line != opening) {
        body.push_str(line);
        body.push('\n');
        if line == "}" {
            break;
        }
    }
    assert!(body.ends_with("}\n"), "{path}: no function {name}");
    body
}

/// The low bar's desktop browsers are held at their floors by the version
/// their binary says (run.sh), a binary that says none read as none.
#[test]
fn a_browsers_major_version_is_read_from_its_binary() {
    let major_version = function("e2e/run.sh", "major_version");
    let script = format!(
        r#"chrome() {{ echo "Google Chrome for Testing 124.0.6367.207 "; }}
firefox() {{ echo "Mozilla Firefox 128.0.3"; }}
broken() {{ return 1; }}
{major_version}
echo "[$(major_version chrome)] [$(major_version firefox)] [$(major_version broken)]""#
    );
    let output = run(&script, &[], &[]);
    assert_eq!(
        stdout(&output).trim(),
        "[124] [128] []",
        "{}",
        stderr(&output)
    );
}

/// A Simulator's boot is held to its time (`in_time`): a command that runs
/// past it is stopped with 124, one that ends in time keeps its status
/// and its output.
#[test]
fn a_command_past_its_time_is_stopped() {
    let in_time = function("e2e/lib/in_time.sh", "in_time");
    let script = format!(
        r#"{in_time}
started=$SECONDS
status=0; in_time 1 sleep 30 || status=$?
echo "late $status $((SECONDS - started))"
status=0; said=$(in_time 5 echo said) || status=$?
echo "in time $status $said"
status=0; in_time 5 false || status=$?
echo "failed $status""#
    );
    let output = run(&script, &[], &[]);
    let said = stdout(&output);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 3, "{said}{}", stderr(&output));
    let late: Vec<&str> = lines[0].split(' ').collect();
    assert_eq!(late[..2], ["late", "124"], "{said}");
    assert!(
        late[2].parse::<u32>().is_ok_and(|seconds| seconds <= 3),
        "{said}"
    );
    assert_eq!(lines[1], "in time 0 said", "{said}");
    assert_eq!(lines[2], "failed 1", "{said}");
}

/// The words of run.sh's array `name`, written on one line, indented or
/// not.
fn array(name: &str) -> Vec<String> {
    let opening = format!("{name}=(");
    read("e2e/run.sh")
        .lines()
        .find_map(|line| line.trim().strip_prefix(&opening)?.strip_suffix(')'))
        .unwrap_or_else(|| panic!("run.sh: no array {name}"))
        .split_whitespace()
        .map(str::to_string)
        .collect()
}

/// `script` run by bash under the scripts' own `set -euo pipefail`, its
/// arguments `$1`, `$2`…, `env` added.
fn run(script: &str, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(bash());
    command
        .arg("-c")
        .arg(format!("set -euo pipefail\n{script}"))
        .arg("bash")
        .args(args)
        .stdin(Stdio::null());
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().expect("bash runs")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A folder of the test's own under the system's temporary one, removed
/// when it goes.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let path =
            std::env::temp_dir().join(format!("starter-scripts-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn str(&self) -> &str {
        self.0.to_str().expect("a temporary folder in UTF-8")
    }

    /// `relative` written under the folder, its folders made.
    fn write(&self, relative: &str, contents: &str) -> PathBuf {
        let path = self.0.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|e| panic!("{}: {e}", parent.display()));
        }
        fs::write(&path, contents).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        path
    }

    /// `relative` written under the folder as a program anyone may run.
    fn executable(&self, relative: &str, contents: &str) -> PathBuf {
        let path = self.write(relative, contents);
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755))
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A lane run.sh doesn't know stops with exit 2 and the lanes it does,
/// before anything is built or started: a mistyped lane would otherwise
/// build the site for nothing. The 13-inch iPad's lanes among them, gone
/// since 2026-12-08.
#[test]
fn an_unknown_lane_is_refused_before_the_build() {
    let scratch = Scratch::new("unknown-lane");
    scratch.write("e2e/run.sh", &read("e2e/run.sh"));
    scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch.write("ci/lib.sh", &read("ci/lib.sh"));
    for lane in [
        "nosuch",
        "ipad",
        "ipad-low",
        "ipad-beta",
        "app-low",
        "app-ios-low",
        "app-ipad-beta",
        "app-iphone",
        "app",
        "app-ios",
        "app-ipad",
        "app-ios-27-low",
    ] {
        let refused = Command::new(bash())
            .arg(scratch.path().join("e2e/run.sh"))
            .arg(lane)
            .env_remove("E2E_LANES")
            .env_remove("E2E_HALF")
            .stdin(Stdio::null())
            .output()
            .expect("the copy of run.sh runs");
        assert_eq!(
            refused.status.code(),
            Some(2),
            "{lane}: {}",
            stderr(&refused)
        );
        assert!(
            stderr(&refused).contains(&format!("unknown browser: {lane}")),
            "{lane}: {}",
            stderr(&refused)
        );
        assert!(
            !scratch.path().join("target").exists(),
            "{lane}: something started before the refusal"
        );
    }
}

/// An app's lane named for a system other than its platform's newest
/// (`app_systems`) stops with exit 2 and the apps' lanes, before anything
/// is built or started: an older system is tested again only at go-live.
#[test]
fn an_app_lane_on_another_system_is_refused_with_the_apps_lanes() {
    let scratch = Scratch::new("app-system");
    scratch.write("e2e/run.sh", &read("e2e/run.sh"));
    scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch.write("ci/lib.sh", &read("ci/lib.sh"));
    for lane in ["app-android-16", "app-ios-26", "app-ipad-28"] {
        let refused = Command::new(bash())
            .arg(scratch.path().join("e2e/run.sh"))
            .arg(lane)
            .env_remove("E2E_LANES")
            .env_remove("E2E_HALF")
            .stdin(Stdio::null())
            .output()
            .expect("the copy of run.sh runs");
        assert_eq!(
            refused.status.code(),
            Some(2),
            "{lane}: {}",
            stderr(&refused)
        );
        assert!(
            stderr(&refused).contains(&format!(
                "no lane {lane}: the apps' lanes are app-android-17 app-ios-27 app-ipad-27"
            )),
            "{lane}: {}",
            stderr(&refused)
        );
        assert!(
            !scratch.path().join("target").exists(),
            "{lane}: something started before the refusal"
        );
    }
}

/// A full run's two halves (`E2E_HALF`, e2e/full.sh) are each bar whole,
/// every lane once, and the test machine's hold no Android emulator: a
/// lane added to a bar and to no half would never run.
#[test]
fn a_full_runs_two_halves_are_each_bar_whole() {
    for (bar, halves) in [
        (["main", "tablets"], ["test_high", "dev_high"]),
        (["low_main", "low_tablets"], ["test_low", "dev_low"]),
    ] {
        let mut whole: Vec<String> = bar.iter().flat_map(|name| array(name)).collect();
        let mut split: Vec<String> = halves.iter().flat_map(|name| array(name)).collect();
        whole.sort();
        split.sort();
        assert_eq!(split, whole, "{halves:?} against {bar:?}");
        let test = array(halves[0]);
        assert!(
            test.iter().all(|lane| !lane.starts_with("android")),
            "{}: an Android emulator on the test machine: {test:?}",
            halves[0]
        );
    }
    // A big M1's nine at once, a third list of the same lanes.
    let mut top: Vec<String> = ["main", "tablets"]
        .iter()
        .flat_map(|name| array(name))
        .collect();
    let mut at_once = array("all_at_once");
    top.sort();
    at_once.sort();
    assert_eq!(at_once, top, "all_at_once against main and tablets");
}

/// A full run's half run.sh doesn't know, or one given with a bar it does
/// not split, stops with exit 2 and why, before the build: the whole bar
/// run in its place would put both emulators beside the Simulators.
#[test]
fn an_unknown_half_or_one_with_a_bar_it_does_not_split_is_refused() {
    let scratch = Scratch::new("half");
    scratch.write("e2e/run.sh", &read("e2e/run.sh"));
    scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch.write("ci/lib.sh", &read("ci/lib.sh"));
    for (half, bar, said) in [
        ("m1", "high", "E2E_HALF is test or dev, not m1"),
        (
            "test",
            "chrome",
            "E2E_HALF splits high and low alone, not chrome",
        ),
        (
            "dev",
            "beta",
            "E2E_HALF splits high and low alone, not beta",
        ),
    ] {
        let refused = Command::new(bash())
            .arg(scratch.path().join("e2e/run.sh"))
            .arg(bar)
            .env("E2E_HALF", half)
            .env_remove("E2E_LANES")
            .stdin(Stdio::null())
            .output()
            .expect("the copy of run.sh runs");
        assert_eq!(refused.status.code(), Some(2), "{half} {bar}");
        assert!(stderr(&refused).contains(said), "{}", stderr(&refused));
        assert!(
            !scratch.path().join("target").exists(),
            "{half} {bar}: something started before the refusal"
        );
    }
    // A half beside E2E_LANES, which would win over it silently.
    let refused = Command::new(bash())
        .arg(scratch.path().join("e2e/run.sh"))
        .arg("high")
        .env("E2E_HALF", "test")
        .env("E2E_LANES", "chrome")
        .stdin(Stdio::null())
        .output()
        .expect("the copy of run.sh runs");
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("not E2E_LANES as well"),
        "{}",
        stderr(&refused)
    );
    assert!(
        !scratch.path().join("target").exists(),
        "E2E_LANES: something started before the refusal"
    );
}

/// The Mac's own bash 3.2 lacks `${browsers[-1]}`: run.sh says so and
/// stops before anything, never dying later with words that name no cause
/// (as an islands app on this stack found, 2026-11-18). Shown where
/// `/bin/bash` is older than 4, as on every Mac.
#[test]
fn an_old_bash_is_refused_with_its_reason_before_anything_starts() {
    let Ok(version) = Command::new("/bin/bash")
        .args(["-c", "echo ${BASH_VERSINFO[0]}"])
        .output()
    else {
        return;
    };
    if stdout(&version).trim().parse::<u32>().unwrap_or(0) >= 4 {
        return;
    }
    let scratch = Scratch::new("old-bash");
    scratch.write("e2e/run.sh", &read("e2e/run.sh"));
    scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch.write("ci/lib.sh", &read("ci/lib.sh"));
    let refused = Command::new("/bin/bash")
        .arg(scratch.path().join("e2e/run.sh"))
        .arg("chrome")
        .stdin(Stdio::null())
        .output()
        .expect("the copy of run.sh runs");
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("needs bash 4 or newer"),
        "{}",
        stderr(&refused)
    );
    assert!(
        !scratch.path().join("target").exists(),
        "something started before the refusal"
    );
}

/// A lane a half's bar starts (E2E_BUILT) is never refused for the half:
/// run.sh keeps E2E_HALF from the lanes it starts, and a lane that still
/// has it in its environment passes the half's check, so every lane of a
/// full run runs (the review of 2026-12-02: each lane refused itself, and
/// a stale summary was logged). Shown with a lane run.sh doesn't know,
/// which gets past the half's check to the lane's own refusal.
#[test]
fn a_lane_a_halfs_bar_starts_is_not_refused_for_the_half() {
    let scratch = Scratch::new("half-lane");
    scratch.write("e2e/run.sh", &read("e2e/run.sh"));
    scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch.write("ci/lib.sh", &read("ci/lib.sh"));
    let lane = Command::new(bash())
        .arg(scratch.path().join("e2e/run.sh"))
        .arg("nosuch")
        .env("E2E_HALF", "test")
        .env("E2E_BUILT", "1")
        .env_remove("E2E_LANES")
        .stdin(Stdio::null())
        .output()
        .expect("the copy of run.sh runs");
    assert!(
        stderr(&lane).contains("unknown browser: nosuch"),
        "{}",
        stderr(&lane)
    );
    assert!(
        read("e2e/run.sh").contains("export -n E2E_HALF"),
        "run.sh keeps E2E_HALF from the lanes it starts"
    );
}

/// A second app lane of a platform is refused at the platform's lock, the
/// lock left to the run that holds it, nothing started: a platform's lanes
/// build into the same folders. Shown on Android's app lane, the lock made
/// here as a run holding it would; where something on the Mac holds the
/// lane's ports, run.sh stops at them first, and the test has nothing to
/// show.
#[test]
fn a_second_app_lane_of_a_platform_is_refused_at_its_lock() {
    let ports = [5180, 9535, 1120, 8120];
    if !ports
        .into_iter()
        .all(|port| std::net::TcpListener::bind(("127.0.0.1", port)).is_ok())
    {
        eprintln!("the app lane's ports are held on this Mac: the lock is not reached");
        return;
    }
    let scratch = Scratch::new("app-lock");
    scratch.write("e2e/run.sh", &read("e2e/run.sh"));
    scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch.write("ci/lib.sh", &read("ci/lib.sh"));
    scratch.write(
        "src-tauri/tauri.conf.json",
        &read("src-tauri/tauri.conf.json"),
    );
    let lock = scratch.path().join("target/e2e/app-android.lock");
    fs::create_dir_all(&lock).unwrap_or_else(|e| panic!("{}: {e}", lock.display()));
    let refused = Command::new(bash())
        .arg(scratch.path().join("e2e/run.sh"))
        .arg("app-android-17")
        .env("E2E_BUILT", "1")
        .env_remove("E2E_LANES")
        .env_remove("E2E_HALF")
        .stdin(Stdio::null())
        .output()
        .expect("the copy of run.sh runs");
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("no second android app lane beside another"),
        "{}",
        stderr(&refused)
    );
    assert!(
        lock.is_dir(),
        "the refused run took another run's lock away"
    );
    let lane = scratch.path().join("target/e2e/app-android-17");
    for started in ["server.log", "server.pid", "mailpit.db", "driver.log"] {
        assert!(
            !lane.join(started).exists(),
            "{started}: the refused lane started something"
        );
    }
}

/// The iPad's lane is refused while the iPhone's holds the iOS lock: the
/// two build the same app into the same folders. Where Appium is not on
/// this Mac, or a run holds the lane's ports, run.sh stops before the
/// lock, and the test has nothing to show.
#[test]
fn the_ipads_app_lane_is_refused_while_the_iphones_holds_the_lock() {
    let ports = [5183, 9538, 1123, 8123, 8223];
    let appium = Command::new("sh")
        .args(["-c", "command -v appium"])
        .output()
        .is_ok_and(|out| out.status.success());
    if !appium
        || !ports
            .into_iter()
            .all(|port| std::net::TcpListener::bind(("127.0.0.1", port)).is_ok())
    {
        eprintln!("no Appium here, or the lane's ports held: the lock is not reached");
        return;
    }
    let scratch = Scratch::new("ios-lock");
    scratch.write("e2e/run.sh", &read("e2e/run.sh"));
    scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch.write("ci/lib.sh", &read("ci/lib.sh"));
    scratch.write(
        "src-tauri/tauri.conf.json",
        &read("src-tauri/tauri.conf.json"),
    );
    let lock = scratch.path().join("target/e2e/app-ios.lock");
    fs::create_dir_all(&lock).unwrap_or_else(|e| panic!("{}: {e}", lock.display()));
    let refused = Command::new(bash())
        .arg(scratch.path().join("e2e/run.sh"))
        .arg("app-ipad-27")
        // Past a lock check that failed, no real Simulator to boot.
        .env("E2E_IPAD_APP", "no such Simulator")
        .env("E2E_BUILT", "1")
        .env_remove("E2E_LANES")
        .env_remove("E2E_HALF")
        .stdin(Stdio::null())
        .output()
        .expect("the copy of run.sh runs");
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("no second ios app lane beside another"),
        "{}",
        stderr(&refused)
    );
    assert!(
        lock.is_dir(),
        "the refused run took another run's lock away"
    );
}

/// A lane that ends while `lanes_running` reads it is no lane, and the
/// script goes on: gone before `lsof` reads its folder, or after it and
/// before `ps` reads its command line (an islands app on this stack,
/// 2026-12-02: run.sh stopped without a word). `pgrep`, `lsof` and `ps`
/// stand-ins, the function's own text.
#[test]
fn a_lane_ending_while_it_is_read_stops_nothing() {
    let scratch = Scratch::new("lane-gone");
    let root = fs::canonicalize(scratch.path()).expect("the scratch folder");
    let root = root.to_str().expect("UTF-8");
    let lanes_running = function("e2e/lib/site.sh", "lanes_running");
    for gone in ["at lsof", "at ps"] {
        let script = format!(
            r#"root=$1
pgrep() {{ echo 99999; }}
lsof() {{ [[ $GONE == "at lsof" ]] && return 1; echo "n$root"; }}
ps() {{ if [[ $* == *command=* ]]; then echo "ps: no such process" >&2; return 1; fi; command ps "$@"; }}
{lanes_running}
lanes_running
echo "went on""#
        );
        // Called plainly, not inside `$(…)`, where bash runs a function
        // without `set -e` and a failure inside never stops it: there the
        // test passed without the fix (an islands app on this stack's
        // probe, 2026-12-08).
        let output = run(&script, &[root], &[("GONE", gone)]);
        assert!(
            output.status.success() && stdout(&output).trim() == "went on",
            "gone {gone}: {:?}, {}{}",
            output.status,
            stdout(&output),
            stderr(&output)
        );
    }
}

/// A lane's app build that fails is a failure to its caller, the build's
/// own status, inside the `$(…) ||` run.sh calls it in (the review of
/// 2026-12-02: errexit is off there, and a failed build read as built).
#[test]
fn a_failed_app_build_is_said_failed() {
    let scratch = Scratch::new("built");
    scratch.executable("src-tauri/app-for.sh", "#!/bin/sh\necho partial\nexit 3\n");
    let built = function("e2e/run.sh", "built");
    let said = run(
        &format!(
            "root=$1 lane=$1 site=5180\n{built}\nif path=$(built ios); then echo \"built $path\"; else echo \"failed $?\"; fi"
        ),
        &[scratch.str()],
        &[],
    );
    assert!(said.status.success(), "{}", stderr(&said));
    assert_eq!(stdout(&said).trim(), "failed 3");
    assert!(
        !scratch.path().join("app-build.pid").exists(),
        "the build's pid left behind"
    );
}

/// A family's own boot watcher, a subshell of the family's run.sh with its
/// words, is no lane beside the family's lanes: else every lane of `apps`
/// refused itself (the review of 2026-12-02). Shown with `lanes_running`
/// in a stand-in run.sh that starts a watcher and a lane as `family` does.
#[test]
fn a_familys_own_watcher_is_no_lane_beside_its_lane() {
    let scratch = Scratch::new("watcher");
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    let stand_in = scratch.write(
        "e2e/run.sh",
        "root=$(cd \"$(dirname \"$0\")/..\" && pwd)\n\
         source \"$root/e2e/lib/site.sh\"\n\
         if [[ $1 == apps ]]; then\n\
         \x20 ( for _ in $(seq 50); do sleep 0.1; done ) &\n\
         \x20 watcher=$!\n\
         \x20 bash \"$0\" app-android-17\n\
         \x20 kill \"$watcher\" 2>/dev/null\n\
         \x20 exit 0\n\
         fi\n\
         echo \"running: [$(lanes_running)]\"\n",
    );
    let said = Command::new(bash())
        .arg(&stand_in)
        .arg("apps")
        .current_dir(scratch.path())
        .stdin(Stdio::null())
        .output()
        .expect("the stand-in runs");
    assert_eq!(stdout(&said).trim(), "running: []", "{}", stderr(&said));
}

/// An app's lane runs alone: refused while another lane of the repo runs,
/// and a lane refused beside an app's lane. The other lane a stand-in, a
/// bash running a `run.sh` that only sleeps, in the copy's folder, as a
/// real lane's process looks to `lanes_running`.
#[test]
fn an_app_lane_runs_alone() {
    for (running, started, said) in [
        (
            "chrome",
            "app-ios-27",
            "no app lane beside other lanes: chrome",
        ),
        (
            "app-android-17",
            "chrome",
            "no lane beside an app lane: app-android-17",
        ),
    ] {
        let scratch = Scratch::new(&format!("alone-{started}"));
        scratch.write("e2e/run.sh", &read("e2e/run.sh"));
        scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
        scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
        scratch.write("ci/lib.sh", &read("ci/lib.sh"));
        scratch.write(
            "src-tauri/tauri.conf.json",
            &read("src-tauri/tauri.conf.json"),
        );
        // A bash that stays one (no `exec`) and ends within a tenth of a
        // second of its kill.
        let sleeper = scratch.write(
            "other/e2e/run.sh",
            "for _ in $(seq 200); do sleep 0.1; done\n",
        );
        let mut other = Command::new(bash())
            .arg(&sleeper)
            .arg(running)
            .current_dir(scratch.path())
            .stdin(Stdio::null())
            .spawn()
            .expect("the stand-in lane starts");
        let refused = Command::new(bash())
            .arg(scratch.path().join("e2e/run.sh"))
            .arg(started)
            .current_dir(scratch.path())
            // Past a refusal that failed, no real device or driver to start.
            .env("E2E_IPHONE_APP", "no such Simulator")
            .env("CHROMEDRIVER", "/no/such/chromedriver")
            .env("E2E_BUILT", "1")
            .env_remove("E2E_LANES")
            .env_remove("E2E_HALF")
            .stdin(Stdio::null())
            .output()
            .expect("the copy of run.sh runs");
        let _ = other.kill();
        let _ = other.wait();
        assert_eq!(
            refused.status.code(),
            Some(1),
            "{started} beside {running}: {}",
            stderr(&refused)
        );
        assert!(
            stderr(&refused).contains(said),
            "{started} beside {running}: {}",
            stderr(&refused)
        );
    }
}

/// The apps' bar's second checkout (`E2E_IOS_CHECKOUT`) refused before the
/// build where it is this one, no checkout at all, or one with changes a
/// checkout would throw away.
#[test]
fn the_apps_bars_second_checkout_is_clean_and_its_own_or_refused() {
    let scratch = with_run_sh("ios-checkout");
    let plain = scratch.path().join("plain");
    scratch.write("plain/notes.txt", "no repository here\n");
    let changed = scratch.path().join("changed");
    scratch.write("changed/notes.txt", "never committed\n");
    let made = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&changed)
        .status()
        .expect("git runs");
    assert!(made.success(), "the changed checkout made");
    let here = scratch.path().to_string_lossy().into_owned();
    for checkout in [
        here.as_str(),
        &plain.to_string_lossy(),
        &changed.to_string_lossy(),
        "/no/such/checkout",
    ] {
        let refused = run_sh(&scratch, &["apps"], &[("E2E_IOS_CHECKOUT", checkout)]);
        assert_eq!(
            refused.status.code(),
            Some(2),
            "{checkout}: {}",
            stderr(&refused)
        );
        assert!(
            stderr(&refused).contains("a clean checkout of its own, not this one"),
            "{checkout}: {}",
            stderr(&refused)
        );
        assert_nothing_started(&scratch, "app-android-17", checkout);
    }
}

/// A copy of run.sh, its site's file and the app's config (every lane reads
/// the app's id) in a folder of its own: no lane of the repo's is seen
/// beside it, and nothing of the repo's is touched.
fn with_run_sh(name: &str) -> Scratch {
    let scratch = Scratch::new(name);
    scratch.write("e2e/run.sh", &read("e2e/run.sh"));
    scratch.write("e2e/lib/in_time.sh", &read("e2e/lib/in_time.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch.write("ci/lib.sh", &read("ci/lib.sh"));
    scratch.write(
        "src-tauri/tauri.conf.json",
        &read("src-tauri/tauri.conf.json"),
    );
    scratch
}

/// The copy's run.sh started with `args`, the caller's lane variables taken
/// out, `env` added.
fn run_sh(scratch: &Scratch, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(bash());
    command
        .arg(scratch.path().join("e2e/run.sh"))
        .args(args)
        .current_dir(scratch.path())
        .env_remove("E2E_LANES")
        .env_remove("E2E_HALF")
        .env_remove("E2E_BUILT")
        .env_remove("E2E_LOW")
        .env_remove("E2E_BETA")
        .stdin(Stdio::null());
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().expect("the copy of run.sh runs")
}

/// Whether every port in `ports` is free on this Mac: where a run holds
/// one, run.sh stops at it first, and a test past it has nothing to show.
fn ports_free(ports: &[u16]) -> bool {
    ports
        .iter()
        .all(|port| std::net::TcpListener::bind(("127.0.0.1", *port)).is_ok())
}

/// The low bar's folder under the scratch copy (`E2E_LOW`), its Chrome and
/// Firefox stand-ins saying `chrome` and `firefox` to `--version`, and the
/// low Chrome's driver.
fn low_browsers(scratch: &Scratch, chrome: &str, firefox: &str) -> String {
    for (binary, said) in [
        (
            "chrome-124/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing",
            chrome,
        ),
        ("firefox-128/Firefox.app/Contents/MacOS/firefox", firefox),
        ("chromedriver-124/chromedriver-mac-arm64/chromedriver", ""),
    ] {
        scratch.executable(
            &format!("low/{binary}"),
            &format!("#!/bin/sh\necho '{said}'\n"),
        );
    }
    format!("{}/low", scratch.str())
}

/// What a refused lane must not have started: its site, its Mailpit, its
/// driver, its start mark.
fn assert_nothing_started(scratch: &Scratch, lane: &str, why: &str) {
    let folder = scratch.path().join("target/e2e").join(lane);
    for started in ["started", "server.log", "mailpit.db", "driver.log"] {
        assert!(
            !folder.join(started).exists(),
            "{lane}: {started}, the lane started {why}"
        );
    }
}

/// A low-bar desktop lane whose binary is another version than its floor
/// stops with both and exit 1, before its ports and its build: a folder
/// named for one version can hold another.
#[test]
fn a_low_bar_browser_off_its_floor_is_refused_before_its_build() {
    let scratch = with_run_sh("floor-off");
    let low = low_browsers(
        &scratch,
        "Google Chrome for Testing 125.0.6422.60",
        "Mozilla Firefox 127.0",
    );
    for (lane, said) in [
        ("chrome-low", "the low bar's chrome-low is 125, not 124"),
        ("firefox-low", "the low bar's firefox-low is 127, not 128"),
    ] {
        let refused = run_sh(&scratch, &[lane], &[("E2E_LOW", low.as_str())]);
        assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
        assert!(
            stderr(&refused).contains(&format!("{said} (docs/testing.md, The Low Bar)")),
            "{}",
            stderr(&refused)
        );
        assert_nothing_started(&scratch, lane, "off its floor");
    }
    assert!(
        !scratch.path().join("target/e2e/debug").exists(),
        "a lane off its floor built the site"
    );
}

/// The low bar's Android lanes stop on another Chrome than the floor's,
/// the one chrome-low runs: the Play Store moved an islands app's low
/// emulators to 156 without a word (2026-10-29), and the lanes ran on it
/// as if on 124. Read from run.sh: the check runs only on a booted
/// emulator.
#[test]
fn the_low_android_lanes_stop_on_another_chrome() {
    let run = read("e2e/run.sh");
    assert!(
        run.contains(
            r#"if [[ $browser == *-low && $chrome != "${E2E_ANDROID_LOW_CHROME:-124}" ]]; then"#
        ),
        "run.sh: the low Android lanes take whatever Chrome the emulator has"
    );
    assert!(
        run.contains("$low_browsers/chrome-124/"),
        "run.sh: chrome-low and the low Android lanes name two floors"
    );
}

/// A lane run alone stops at its build, exit 1, while the scan of its repo
/// runs: they share one site, and a build rewrites its CSS and WASM under
/// it. Shown on the low Chrome's lane at its floor beside a stand-in scan;
/// where a run of the Mac's holds the lane's ports, run.sh stops at them
/// first, and the test has nothing to show.
#[test]
fn a_lane_run_alone_is_refused_at_its_build_while_the_scan_runs() {
    if !ports_free(&[5169, 9524, 1109, 8109]) {
        eprintln!("chrome-low's ports are held on this Mac: the build is not reached");
        return;
    }
    let scratch = with_run_sh("build-beside-scan");
    let low = low_browsers(
        &scratch,
        "Google Chrome for Testing 124.0.6367.207",
        "Mozilla Firefox 128.0.3",
    );
    // A bash that stays one (no `exec`) and ends within a tenth of a
    // second of its kill.
    let scan = scratch.write(
        "security/scan.sh",
        "for _ in $(seq 200); do sleep 0.1; done\n",
    );
    let mut scanning = Command::new(bash())
        .arg(&scan)
        .current_dir(scratch.path())
        .stdin(Stdio::null())
        .spawn()
        .expect("the stand-in scan starts");
    let refused = run_sh(&scratch, &["chrome-low"], &[("E2E_LOW", low.as_str())]);
    let _ = scanning.kill();
    let _ = scanning.wait();
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("a lane or the scan is running in this repo (scan "),
        "{}",
        stderr(&refused)
    );
    assert_nothing_started(&scratch, "chrome-low", "beside the scan");
    assert!(
        !scratch.path().join("target/e2e/debug").exists(),
        "the lane built beside the scan"
    );
}

/// `lanes_running` and `cargo` as stand-ins for `build`: the runs going are
/// `$going` (never `$others`, which `build` declares its own), each cargo
/// command a line in `$calls`.
const BUILD_STAND_INS: &str = r#"lanes_running() { [[ -z $going ]] || printf '%s\n' "$going"; }
cargo() { echo "cargo $*" >>"$calls"; }
"#;

/// `build` names each run going once and builds nothing beside them; with
/// none, it builds the site and the tests, then runs the harness's own unit
/// tests, so a broken harness stops the run before any lane.
#[test]
fn build_refuses_beside_a_run_going_and_otherwise_builds_the_site_and_the_tests() {
    let scratch = Scratch::new("build");
    let calls = scratch.path().join("calls.txt");
    let calls_at = calls.to_str().expect("UTF-8");
    let build = function("e2e/lib/site.sh", "build");
    let script = format!("going=$1 calls=$2\n{BUILD_STAND_INS}{build}\nbuild");

    let refused = run(&script, &["edge\nedge\nscan", calls_at], &[]);
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("a lane or the scan is running in this repo (edge scan )"),
        "{}",
        stderr(&refused)
    );
    assert!(!calls.exists(), "cargo ran beside a run going");

    let built = run(&script, &["", calls_at], &[]);
    assert!(built.status.success(), "{}", stderr(&built));
    let text = read(calls_at);
    let ran: Vec<&str> = text.lines().collect();
    assert_eq!(
        ran,
        [
            "cargo leptos build --split",
            "cargo test --manifest-path e2e/Cargo.toml --no-run",
            "cargo test --manifest-path e2e/Cargo.toml --lib"
        ],
        "{ran:?}"
    );
}

/// A lane whose site's port something else holds stops with the port and
/// exit 1 (`ports_free`), before its build and its database: two sites on
/// one port would be one lane's tests on another's. Shown on the low
/// Firefox's lane, its browser a stand-in; its site's port held here,
/// unless a run of the Mac's holds it already.
#[test]
fn a_lane_whose_port_is_taken_refuses_before_its_build() {
    let scratch = with_run_sh("port-taken");
    let low = low_browsers(
        &scratch,
        "Google Chrome for Testing 124.0.6367.207",
        "Mozilla Firefox 128.0.3",
    );
    let held = std::net::TcpListener::bind(("127.0.0.1", 5170)).ok();
    let refused = run_sh(
        &scratch,
        &["firefox-low"],
        &[("E2E_LOW", low.as_str()), ("E2E_BUILT", "1")],
    );
    drop(held);
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("port 5170 is taken"),
        "{}",
        stderr(&refused)
    );
    assert_nothing_started(&scratch, "firefox-low", "over a taken port");
    assert!(
        read(
            scratch
                .path()
                .join("target/e2e/firefox-low/boot.txt")
                .to_str()
                .expect("UTF-8")
        )
        .starts_with("did not boot firefox-low"),
        "the lane's boot.txt does not say it did not boot"
    );
}

/// The lanes of run.sh's numbers' table (`chrome) n=0 ;;`), in its order.
fn run_sh_lanes() -> Vec<String> {
    read("e2e/run.sh")
        .lines()
        .filter_map(|line| {
            let (name, rest) = line.trim().split_once(") n=")?;
            let number = rest.strip_suffix(" ;;")?;
            (number.parse::<u32>().is_ok()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
            .then(|| name.to_string())
        })
        .collect()
}

/// The bars of run.sh's bars' line (`if [[ $browser =~ ^(desktop|…)$ ]]`),
/// none on any other line.
fn bars_on(line: &str) -> Option<Vec<String>> {
    let (bars, _) = line
        .strip_prefix("if [[ $browser =~ ^(")?
        .split_once(")$ ]]; then")?;
    Some(bars.split('|').map(str::to_string).collect())
}

/// The bars run.sh takes, from its bars' line.
fn bars() -> Vec<String> {
    read("e2e/run.sh")
        .lines()
        .find_map(bars_on)
        .expect("run.sh: the bars' line")
}

fn sorted(mut lanes: Vec<String>) -> Vec<String> {
    lanes.sort();
    lanes
}

/// The arrays `code` spreads (`"${name[@]}"`), in order.
fn arrays_in(code: &str) -> Vec<String> {
    code.split("\"${")
        .skip(1)
        .filter_map(|rest| rest.split_once("[@]}"))
        .map(|(name, _)| name)
        .filter(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .map(str::to_string)
        .collect()
}

/// A bar's arm: its names, the arrays it hands to `family` (started) and to
/// `browsers` (summed up), each sorted, once.
type Arm = (Vec<String>, Vec<String>, Vec<String>);

/// Each arm of the bars' `case`.
fn bar_arms() -> Vec<Arm> {
    let text = read("e2e/run.sh");
    let mut arms: Vec<Arm> = Vec::new();
    for line in text
        .lines()
        .skip_while(|line| bars_on(line).is_none())
        .skip_while(|line| line.trim() != "case $browser in")
        .skip(1)
        .take_while(|line| line.trim() != "esac")
    {
        let mut code = line.trim();
        if code.starts_with('#') || code.is_empty() {
            continue;
        }
        if let Some((names, rest)) = code.split_once(')')
            && names
                .split('|')
                .all(|name| name.trim().chars().all(|c| c.is_ascii_lowercase()))
        {
            let names = names.split('|').map(|name| name.trim().to_string());
            arms.push((names.collect(), Vec::new(), Vec::new()));
            code = rest;
        }
        let Some((_, started, summed)) = arms.last_mut() else {
            panic!("run.sh: a line before the bars' first arm: {code}");
        };
        if code.contains("family ") {
            started.extend(arrays_in(code));
        }
        if let Some((_, rest)) = code.split_once("browsers=(") {
            summed.extend(arrays_in(rest.split(')').next().unwrap_or_default()));
        }
    }
    for (_, started, summed) in &mut arms {
        started.sort();
        started.dedup();
        summed.sort();
        summed.dedup();
    }
    arms
}

/// Every bar starts its own lanes and sums up the same: an arm that names
/// one array and starts another would run lanes and report others. `high`
/// and `all`, one arm: all at once on a big M1, else `main` then `tablets`.
#[test]
fn every_bar_starts_and_sums_up_its_own_lanes() {
    let arms = bar_arms();
    let bars = bars();
    for bar in &bars {
        let found: Vec<_> = arms.iter().filter(|arm| arm.0.contains(bar)).collect();
        assert_eq!(
            found.len(),
            1,
            "{bar}: {} arms in the bars' case",
            found.len()
        );
        let expected: Vec<&str> = match bar.as_str() {
            "high" | "all" => vec!["all_at_once", "main", "tablets"],
            "low" => vec!["low_main", "low_tablets"],
            name => vec![name],
        };
        assert_eq!(found[0].1, expected, "{bar} starts other lanes");
        assert_eq!(found[0].2, expected, "{bar} sums up other lanes");
    }
    assert_eq!(arms.len(), bars.len() - 1, "an arm no bar takes");
}

/// Every lane of the numbers' table is in its bar once: the top lanes in
/// `main` and `tablets` and all at once, `main` the phones and the desktop
/// browsers; each low lane once, the twin of a top lane; each beta lane
/// once, a desktop lane's twin; each app lane once. A lane added to the
/// table and to no bar would never run in a full run.
#[test]
fn the_bars_hold_every_lane_once() {
    let lanes = run_sh_lanes();
    assert!(lanes.len() >= 18, "run.sh's numbers' table not found");
    let kind = |suffix: &str| -> Vec<String> {
        sorted(
            lanes
                .iter()
                .filter(|lane| lane.ends_with(suffix))
                .cloned()
                .collect(),
        )
    };
    let (low, beta) = (kind("-low"), kind("-beta"));
    let apps = sorted(
        lanes
            .iter()
            .filter(|lane| lane.starts_with("app-"))
            .cloned()
            .collect(),
    );
    let top = sorted(
        lanes
            .iter()
            .filter(|&lane| !low.contains(lane) && !beta.contains(lane) && !apps.contains(lane))
            .cloned()
            .collect(),
    );
    assert_eq!(sorted(array("beta")), beta, "the beta bar");
    for lane in &beta {
        let twin = lane.trim_end_matches("-beta").to_owned();
        assert!(array("desktop").contains(&twin), "{lane}: no desktop twin");
    }
    assert_eq!(
        sorted([array("low_main"), array("low_tablets")].concat()),
        low,
        "the low bar is not its phones and desktop browsers, then its tablets"
    );
    for lane in &low {
        let twin = lane.trim_end_matches("-low").to_owned();
        assert!(top.contains(&twin), "{lane}: no top lane twin");
    }
    assert_eq!(
        sorted(array("main")),
        sorted([array("phones"), array("desktop")].concat()),
        "main is not the phones and the desktop browsers"
    );
    assert_eq!(
        sorted([array("main"), array("tablets")].concat()),
        top,
        "main then tablets"
    );
    assert_eq!(sorted(array("all_at_once")), top, "all at once");
    assert_eq!(sorted(app_lanes()), apps, "the apps");
    assert!(
        read("e2e/run.sh").contains("read -ra apps <<<\"$app_lanes\""),
        "run.sh's apps bar is not the systems' table's lanes"
    );
}

/// Each Android lane's AVD read from its variable, today's AVD its
/// default, and each variable named in the prerequisites: a Mac whose
/// emulators are named otherwise runs the lanes without an edit.
#[test]
fn each_android_lanes_avd_is_its_variables_with_the_usual_default() {
    let run_sh = read("e2e/run.sh");
    let prerequisites = read("docs/prerequisites.md");
    for (lane, variable, default) in [
        ("android", "E2E_AVD_PHONE", "android-phone"),
        ("android-tablet", "E2E_AVD_TABLET", "android-tablet"),
        ("android-low", "E2E_AVD_PHONE_LOW", "android-phone-low"),
        (
            "android-tablet-low",
            "E2E_AVD_TABLET_LOW",
            "android-tablet-low",
        ),
        ("app-android-17", "E2E_AVD_APP", "android-phone-full"),
    ] {
        let line = format!("  {lane}) avd=${{{variable}:-{default}}} ");
        assert!(
            run_sh.lines().any(|each| each.starts_with(&line)),
            "run.sh: no `{}`",
            line.trim()
        );
        assert!(
            prerequisites.contains(&format!("`{variable}`")),
            "docs/prerequisites.md names no {variable}"
        );
    }
    assert_eq!(
        run_sh
            .lines()
            .filter(|line| line.contains(") avd="))
            .count(),
        5,
        "run.sh: an Android lane's AVD outside the table above"
    );
}

/// The apps' lanes as run.sh's systems' table names them: each platform's
/// lane and its system's major (`app-ios-27`).
fn app_lanes() -> Vec<String> {
    let text = read("e2e/run.sh");
    let table = text
        .lines()
        .find_map(|line| {
            line.strip_prefix("declare -A app_systems=(")?
                .strip_suffix(')')
        })
        .expect("run.sh: no `declare -A app_systems=(…)`");
    table
        .split_whitespace()
        .map(|pair| {
            let (platform, system) = pair
                .strip_prefix('[')
                .and_then(|rest| rest.split_once("]="))
                .unwrap_or_else(|| panic!("run.sh: {pair} is no system"));
            let major = system.split('.').next().unwrap_or(system);
            format!("{platform}-{major}")
        })
        .collect()
}

/// An open Safari stops Safari's lane with why, before its port check and
/// its build (safaridriver's session waits behind its windows), and no
/// other lane: Firefox's goes on to its ports. Safari's state a stand-in
/// `pgrep`, every port taken by a stand-in `lsof`: the Mac's own are never
/// asked.
#[test]
fn an_open_safari_stops_the_safari_lane_alone() {
    let scratch = with_run_sh("safari-open");
    scratch.executable("bin/pgrep", "#!/bin/sh\nexit 0\n");
    scratch.executable("bin/lsof", "#!/bin/sh\nexit 0\n");
    let path = format!(
        "{}/bin:{}",
        scratch.str(),
        std::env::var("PATH").unwrap_or_default()
    );
    let env = [("PATH", path.as_str()), ("E2E_BUILT", "1")];
    let safari = run_sh(&scratch, &["safari"], &env);
    assert_eq!(safari.status.code(), Some(1), "{}", stderr(&safari));
    assert!(
        stderr(&safari).contains("Safari is open: quit it first")
            && !stderr(&safari).contains("is taken"),
        "{}",
        stderr(&safari)
    );
    let firefox = run_sh(&scratch, &["firefox"], &env);
    assert_eq!(firefox.status.code(), Some(1), "{}", stderr(&firefox));
    assert!(
        stderr(&firefox).contains("is taken") && !stderr(&firefox).contains("is open"),
        "{}",
        stderr(&firefox)
    );
    for lane in ["safari", "firefox"] {
        assert_nothing_started(&scratch, lane, "its site");
    }
}

/// A lane's output in nextest's own form: six tests passed in no order of
/// time, one flaky, one failed and one timed out (its lines' leading
/// spaces nextest's, kept: no `\` after the opening quote).
const NEXTEST_OUTPUT: &str = "        PASS [   4.264s] (1/9) app-e2e::e2e moves::a
        PASS [  31.293s] (2/9) app-e2e::e2e moves::b
        PASS [   7.566s] (3/9) app-e2e::e2e moves::c
        PASS [  12.000s] (4/9) app-e2e::e2e moves::d
        PASS [   1.500s] (5/9) app-e2e::e2e moves::e
        PASS [  20.250s] (6/9) app-e2e::e2e moves::f
------------
     Summary [ 120.000s] 9 tests run: 7 passed (2 slow, 1 flaky), 1 failed, 1 timed out, 400 skipped
";

/// A lane's summary (`summary` in run.sh) over `output`, the scratch
/// folder standing for run.sh's `target/e2e` (its global `e2e`).
fn summary(scratch: &Scratch, lane: &str, output: &str) -> String {
    let out = scratch.write(&format!("{lane}/nextest.txt"), output);
    let said = run(
        &format!(
            "e2e=$3\n{}\n{}\nsummary \"$1\" \"$2\"",
            function("ci/lib.sh", "nextest_counts"),
            function("e2e/run.sh", "summary")
        ),
        &[lane, out.to_str().expect("UTF-8"), scratch.str()],
        &[],
    );
    assert!(said.status.success(), "{}", stderr(&said));
    stdout(&said)
}

/// The summary counts a skipped test (a pass to nextest) and a flaky one
/// apart from the passed, a timed out one as failed, and lists the five
/// slowest, the slowest first.
#[test]
fn a_lanes_summary_counts_its_tests_and_lists_the_slowest() {
    let scratch = Scratch::new("summary");
    scratch.write(
        "chrome/skipped.txt",
        "moves::a: no hover\nmoves::e: no hover\nmoves::a: no hover\n",
    );
    let said = summary(&scratch, "chrome", NEXTEST_OUTPUT);
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(
        lines[0],
        "== chrome: 4 passed, 1 flaky, 2 failed, 2 skipped"
    );
    assert_eq!(
        lines[1..],
        [
            "   31.293 s  moves::b",
            "   20.250 s  moves::f",
            "   12.000 s  moves::d",
            "   7.566 s  moves::c",
            "   4.264 s  moves::a",
        ]
    );
}

/// A lane whose driver stopped opening sessions is said broken once, with
/// when and why, the tests it never ran counted and their file named, and
/// the engine its first session reported said.
#[test]
fn a_broken_lanes_summary_says_so_once() {
    let scratch = Scratch::new("summary-broken");
    scratch.write("iphone/no-session", "14:32:05: no session hosts\n");
    scratch.write("iphone/not-run.txt", "moves::g\nmoves::h\nmoves::g\n");
    scratch.write("iphone/engine.txt", "Safari 18.6 on iOS 18.6\n");
    let output = format!("{NEXTEST_OUTPUT}        FAIL [   1.000s] (7/9) app-e2e::e2e moves::g\n");
    let said = summary(&scratch, "iphone", &output);
    assert_eq!(said.matches("BROKEN").count(), 1, "{said}");
    assert!(
        said.contains("   BROKEN: no session on this lane since 14:32:05: no session hosts"),
        "{said}"
    );
    assert!(
        said.contains("   2 tests not run after it: target/e2e/iphone/not-run.txt"),
        "{said}"
    );
    assert!(
        said.contains("   engine: Safari 18.6 on iOS 18.6"),
        "{said}"
    );
    assert!(
        !said.contains("moves::g"),
        "a failure said beside BROKEN:\n{said}"
    );
}

/// A test that failed both its tries is named in the lane's summary: every
/// lane retries a failure once (e2e/.config/nextest.toml), so nextest's
/// last lines say `TRY 2 FAIL`, and a timeout `TRY 2 TIMEOUT`.
#[test]
fn a_lanes_summary_names_a_test_that_failed_both_tries() {
    let scratch = Scratch::new("summary-retried");
    let output = "  TRY 1 FAIL [  25.056s] (───) app-e2e::e2e app::the_start_page
  TRY 2 FAIL [  24.055s] (1/2) app-e2e::e2e app::the_start_page
        PASS [  30.000s] (2/2) app-e2e::e2e app::a_page
------------
     Summary [  83.246s] 2 tests run: 1 passed, 1 failed, 1 timed out, 591 skipped
  TRY 2 FAIL [  24.055s] (1/2) app-e2e::e2e app::the_start_page
  TRY 2 TIMEOUT [ 300.000s] (2/2) app-e2e::e2e app::a_slow_page
error: test run failed
";
    let said = summary(&scratch, "app-android-17", output);
    assert!(
        said.starts_with("== app-android-17: 1 passed, 0 flaky, 2 failed, 0 skipped"),
        "{said}"
    );
    for failed in ["app::the_start_page", "app::a_slow_page"] {
        assert!(said.contains(failed), "{failed} not named:\n{said}");
    }
}

/// A lane the family starts and that is refused before its tests (an app
/// lane beside another) says it did not run, which full.sh logs red, never
/// the last run's counts: they were logged under the new hash until
/// 2026-12-05.
#[test]
fn a_refused_lane_shows_none_of_the_last_runs_tests() {
    let scratch = Scratch::new("summary-stale");
    let out = scratch.write("app-android-17/nextest.txt", NEXTEST_OUTPUT);
    scratch.write("app-android-17/skipped.txt", "moves::a: no hover\n");
    let said = run(
        &format!(
            "e2e=$3\n{}\n{}\n{}\nfresh_lane \"$1\"\nsummary \"$1\" \"$2\"",
            function("e2e/run.sh", "fresh_lane"),
            function("ci/lib.sh", "nextest_counts"),
            function("e2e/run.sh", "summary")
        ),
        &[
            "app-android-17",
            out.to_str().expect("UTF-8"),
            scratch.str(),
        ],
        &[],
    );
    assert!(said.status.success(), "{}", stderr(&said));
    assert!(
        stdout(&said).starts_with("== app-android-17: did not run, nextest left no summary"),
        "{}",
        stdout(&said)
    );
}

/// A test that could not start (`exec failed`) counts as failed and an
/// expected failure that passed (`XFAIL`) is named; a run cut short
/// (`3/5 tests run`) counts the two it never ran as failed: each was read
/// as clean until 2026-12-05.
#[test]
fn a_lanes_summary_counts_what_never_ran_clean() {
    let scratch = Scratch::new("summary-short");
    let output = "        PASS [   1.000s] (1/5) app-e2e::e2e moves::a
------------
     Summary [  10.000s] 3/5 tests run: 1 passed, 1 exec failed, 1 failed, 0 skipped
  XFAIL [   1.000s] (2/5) app-e2e::e2e moves::b
        FAIL [   1.000s] (3/5) app-e2e::e2e moves::c
";
    let said = summary(&scratch, "chrome", output);
    assert!(
        said.starts_with("== chrome: 1 passed, 0 flaky, 4 failed, 0 skipped"),
        "{said}"
    );
    assert!(said.contains("moves::b"), "the XFAIL not named:\n{said}");
}

/// A macOS crash report of an emulator's process `pid`, its parent
/// `parent`, the crashed thread's top frame `top`.
fn crash_report(pid: u32, parent: u32, top: &str) -> String {
    format!(
        "{{\"app_name\":\"qemu-system-aarch64\"}}\n{{\"pid\":{pid},\"parentPid\":{parent},\"threads\":[{{\"frames\":[{{\"symbol\":\"idle\"}}]}},{{\"triggered\":true,\"frames\":[{{\"symbol\":\"{top}\"}},{{\"symbol\":\"main\"}}]}}]}}\n"
    )
}

/// The lane's own emulator's crash is said with its top frame and its
/// report, by its process or its parent; another emulator's, and a report
/// older than the lane's start, are not; with no emulator, nothing.
#[test]
fn the_lanes_emulators_crash_is_said_with_its_top_frame() {
    let scratch = Scratch::new("emulator-crash");
    let reports = "home/Library/Logs/DiagnosticReports";
    let started = scratch.write("lane/started", "");
    let now = SystemTime::now();
    let set_age = |path: &Path, seconds: u64| {
        fs::File::options()
            .write(true)
            .open(path)
            .and_then(|file| file.set_modified(now - Duration::from_secs(seconds)))
            .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    };
    set_age(&started, 60);
    let ours = scratch.write(
        &format!("{reports}/qemu-system-aarch64-2026-11-19-120000.ips"),
        &crash_report(4242, 1, "vkQueueSubmit"),
    );
    let child = scratch.write(
        &format!("{reports}/qemu-system-aarch64-2026-11-19-120001.ips"),
        &crash_report(4300, 4242, "gfxstream_decode"),
    );
    scratch.write(
        &format!("{reports}/qemu-system-aarch64-2026-11-19-120002.ips"),
        &crash_report(999, 1, "the_other_lanes"),
    );
    let old = scratch.write(
        &format!("{reports}/qemu-system-aarch64-2026-11-19-110000.ips"),
        &crash_report(4242, 1, "an_earlier_run"),
    );
    set_age(&old, 120);
    let emulator_crash = function("e2e/run.sh", "emulator_crash");
    let crashed = |pid: &str| {
        let said = run(
            &format!("emulator_pid=$1 lane=$2\n{emulator_crash}\nemulator_crash"),
            &[pid, scratch.path().join("lane").to_str().expect("UTF-8")],
            &[("HOME", scratch.path().join("home").to_str().expect("UTF-8"))],
        );
        assert!(said.status.success(), "{}", stderr(&said));
        let mut lines: Vec<String> = stdout(&said).lines().map(str::to_string).collect();
        lines.sort();
        lines
    };
    assert_eq!(
        crashed("4242"),
        [
            format!(
                "the emulator crashed: gfxstream_decode ({})",
                child.display()
            ),
            format!("the emulator crashed: vkQueueSubmit ({})", ours.display()),
        ]
    );
    assert!(crashed("").is_empty());
}

/// A full run's half writes a line a lane to the results log, here the
/// scratch folder's home: green where it booted (its boot.txt says so),
/// ran tests and none failed; red where it did not boot (its summary may
/// be the last run's), passed fewer than none, or ran none; then a line a
/// round with run.sh's exit, green only where every lane was green and
/// run.sh exited 0, red where a lane was red, run.sh failed or no lane
/// said a word (a build that failed), and its last line; the rounds go on
/// past a red one; each half its own rounds; each line in the results log's
/// one shape, the branch `CI_BRANCH`'s, the Mac its chip's (a `sysctl`
/// stand-in, the Mac that keeps the log). Its run.sh a stand-in that
/// prints each bar's lanes and exits as run.sh does, its checkout a git
/// repo of its own, so its hash is read.
#[test]
fn a_full_runs_half_logs_each_lane_and_round() {
    let scratch = Scratch::new("full");
    let checkout = scratch.path().join("checkout");
    scratch.write("checkout/e2e/full.sh", &read("e2e/full.sh"));
    scratch.write("checkout/ci/lib.sh", &read("ci/lib.sh"));
    scratch.executable(
        "checkout/e2e/run.sh",
        "#!/bin/sh\necho \"${CARGO_TARGET_DIR-unset}\" >> \"$HOME/target-dirs\"\nbooted() { mkdir -p \"target/e2e/$1\"; echo \"$2\" > \"target/e2e/$1/boot.txt\"; }\ncase \"$1:$E2E_HALF\" in\n  high:dev) booted android 'booted android in 9 s'; booted android-tablet 'booted android-tablet in 9 s'; echo '== android: 50 passed, 0 flaky, 0 failed, 3 skipped'; echo '== android-tablet: -1 passed, 2 flaky, 0 failed, 3 skipped'; exit 1 ;;\n  low:dev) booted android-low 'did not boot android-low: no session'; booted android-tablet-low 'booted android-tablet-low in 9 s'; echo '== android-low: 4 passed, 0 flaky, 0 failed, 0 skipped'; echo '== android-tablet-low: did not run, nextest left no summary (target/e2e/android-tablet-low/run.txt)' ;;\n  apps:) echo 'error: could not compile' ; exit 101 ;;\n  high:test) booted chrome 'booted chrome in 3 s'; echo '== chrome: 9 passed, 0 flaky, 0 failed, 0 skipped' ;;\n  low:test) booted chrome-low 'booted chrome-low in 3 s'; printf '%s\\n' '        FAIL [   1.000s] (4/9) e2e::moves a_swap_keeps_the_focus' '  TRY 1 FAIL [   1.000s] (───) e2e::moves a_reload_comes_back' '     Summary [   9.000s] 9 tests run: 6 passed, 3 failed, 0 skipped' '        FAIL [   1.000s] (4/9) e2e::moves a_swap_keeps_the_focus' '  TRY 2 FAIL [   2.000s] (5/9) e2e::moves a_reload_comes_back' '  TRY 2 TIMEOUT [  60.000s] (6/9) e2e::swaps a_slow_answer_shows' > target/e2e/chrome-low/nextest.txt; echo '== chrome-low: 6 passed, 0 flaky, 3 failed, 0 skipped'; exit 1 ;;\n  beta:) booted chrome-beta 'booted chrome-beta in 3 s'; echo '== chrome-beta: 9 passed, 1 flaky, 0 failed, 0 skipped' ;;\n  *) echo \"unexpected $1:$E2E_HALF\" >&2; exit 2 ;;\nesac\n",
    );
    let hash = committed(&checkout);
    // Safari is never asked to quit from a test.
    let path = stand_ins(
        &scratch,
        &[("sysctl", "echo 'Apple M1 Max'"), ("osascript", "exit 0")],
    );
    let half = |name: &str| {
        let _ = fs::remove_file(scratch.path().join("results.log"));
        let ran = Command::new(bash())
            .arg(checkout.join("e2e/full.sh"))
            .arg(name)
            .env("PATH", &path)
            .env("HOME", scratch.path())
            .env("E2E_RESULTS_LOG", "results.log")
            .env("CI_BRANCH", "e9t1-words")
            .env("CARGO_TARGET_DIR", CALLERS_TARGET)
            .env_remove("E2E_HALF")
            .stdin(Stdio::null())
            .output()
            .expect("the copy of full.sh runs");
        assert!(ran.status.success(), "{}", stderr(&ran));
        logged(&scratch)
    };
    assert_eq!(
        half("test"),
        [
            format!("{hash} e9t1-words chrome M1 green: 9 passed, 0 flaky, 0 failed, 0 skipped"),
            format!("{hash} e9t1-words round M1 green: 1 high, exit 0"),
            format!(
                "{hash} e9t1-words chrome-low M1 red: 6 passed, 0 flaky, 3 failed, 0 skipped; e2e::moves a_reload_comes_back,e2e::moves a_swap_keeps_the_focus,e2e::swaps a_slow_answer_shows"
            ),
            format!("{hash} e9t1-words round M1 red: 2 low, exit 1"),
            format!(
                "{hash} e9t1-words chrome-beta M1 green: 9 passed, 1 flaky, 0 failed, 0 skipped"
            ),
            format!("{hash} e9t1-words round M1 green: 3 beta, exit 0"),
            format!("{hash} e9t1-words full M1 done: the test half"),
        ]
    );
    assert_eq!(
        half("dev"),
        [
            format!("{hash} e9t1-words android M1 green: 50 passed, 0 flaky, 0 failed, 3 skipped"),
            format!(
                "{hash} e9t1-words android-tablet M1 red: -1 passed, 2 flaky, 0 failed, 3 skipped"
            ),
            format!("{hash} e9t1-words round M1 red: 1 high, exit 1"),
            format!(
                "{hash} e9t1-words android-low M1 red: did not boot (target/e2e/android-low/boot.txt)"
            ),
            format!(
                "{hash} e9t1-words android-tablet-low M1 red: did not run, nextest left no summary (target/e2e/android-tablet-low/run.txt)"
            ),
            format!("{hash} e9t1-words round M1 red: 2 low, exit 0"),
            format!("{hash} e9t1-words round M1 red: 3 apps, no lane ran, exit 101"),
            format!("{hash} e9t1-words full M1 done: the dev half"),
        ]
    );
    let dirs = read(scratch.path().join("target-dirs").to_str().expect("UTF-8"));
    assert!(
        !dirs.is_empty() && dirs.lines().all(|dir| dir == "unset"),
        "a lane built in the caller's target folder: {dirs}"
    );
}

/// The results log lives on one Mac: there a line is appended to it,
/// from any other it goes over ssh to that Mac's log, and never into a
/// log of the other Mac's own; each line names its Mac by the chip
/// (`sysctl` and `ssh` stand-ins).
#[test]
fn a_line_goes_to_the_one_log_and_names_its_mac() {
    let scratch = Scratch::new("to-log");
    let lib = read("ci/lib.sh");
    let send = |chip: &str| {
        let path = stand_ins(
            &scratch,
            &[
                ("sysctl", &format!("echo '{chip}'")),
                (
                    "ssh",
                    &format!(
                        "echo \"$@\" > '{0}/ssh-args'; cat > '{0}/ssh-got'",
                        scratch.str()
                    ),
                ),
            ],
        );
        let said = run(
            &format!("root=$1\n{lib}\necho \"a line $(mac_of)\" | to_log"),
            &[scratch.str()],
            &[("PATH", &path), ("HOME", scratch.str())],
        );
        assert!(said.status.success(), "{}", stderr(&said));
    };

    send("Apple M5 Pro");
    assert_eq!(
        read(&format!("{}/ssh-args", scratch.str())).trim(),
        "m1 cat >> ~/Developer/oxisle-ci-results.log"
    );
    assert_eq!(read(&format!("{}/ssh-got", scratch.str())), "a line M5\n");
    let local = scratch.path().join("Developer/oxisle-ci-results.log");
    assert!(!local.exists(), "a log written on the Mac that keeps none");

    scratch.write("Developer/.keep", "");
    send("Apple M1 Max");
    assert_eq!(
        read(local.to_str().expect("UTF-8")),
        "a line M1\n",
        "the line appended where the log lives"
    );
}

/// git run in `folder`, its commits by a test author: what it printed.
fn git(folder: &Path, args: &[&str]) -> String {
    let done = Command::new("git")
        .args(["-c", "user.name=test", "-c", "user.email=test@example.com"])
        .args(args)
        .current_dir(folder)
        .output()
        .expect("git runs");
    assert!(done.status.success(), "git {args:?}: {}", stderr(&done));
    stdout(&done)
}

/// `folder` made a git repo of its own, everything in it committed: its
/// short hash, as the scripts read it.
fn committed(folder: &Path) -> String {
    git(folder, &["init", "-q"]);
    git(folder, &["add", "."]);
    git(folder, &["commit", "-q", "-m", "a commit"]);
    git(folder, &["rev-parse", "--short=8", "HEAD"])
        .trim()
        .to_string()
}

/// The results log's lines in the scratch folder's home, the date and the
/// time, their first two words, left out.
fn logged(scratch: &Scratch) -> Vec<String> {
    read(scratch.path().join("results.log").to_str().expect("UTF-8"))
        .lines()
        .map(|line| line.splitn(3, ' ').nth(2).unwrap_or_default().to_string())
        .collect()
}

/// ci/run.sh's origin and its checkout: `upstream`, its `main` ci/run.sh
/// beside ci/lib.sh, security/advisories.mjs, an accepted list and an
/// e2e/run.sh that hands its words to the `e2e-run` stand-in, its branch
/// `e9t1-words` one more commit that changes src-tauri/, cloned as
/// `checkout`. The branch's hash.
fn ci_checkout(scratch: &Scratch) -> String {
    ci_checkout_with(scratch, &read("ci/lib.sh"))
}

/// `ci_checkout` with `lib` as its ci/lib.sh: another project's values.
fn ci_checkout_with(scratch: &Scratch, lib: &str) -> String {
    let upstream = scratch.path().join("upstream");
    scratch.write("upstream/ci/run.sh", &read("ci/run.sh"));
    scratch.write("upstream/ci/merge.sh", &read("ci/merge.sh"));
    scratch.write("upstream/ci/watch.sh", &read("ci/watch.sh"));
    scratch.write("upstream/ci/lib.sh", lib);
    scratch.executable("upstream/e2e/run.sh", "#!/bin/sh\nexec e2e-run \"$@\"\n");
    scratch.write(
        "upstream/security/advisories.mjs",
        &read("security/advisories.mjs"),
    );
    scratch.write(
        "upstream/.claude/deps.md",
        "# Dependency check\n\n## Accepted advisories\n\n### npm\n\n- GHSA-gggg-hhhh-iiii, `old-package`.\n",
    );
    scratch.write("upstream/src-tauri/.keep", "");
    committed(&upstream);
    git(&upstream, &["branch", "-q", "-M", "main"]);
    git(&upstream, &["switch", "-q", "-c", "e9t1-words"]);
    scratch.write("upstream/src-tauri/.keep", "changed\n");
    git(&upstream, &["add", "."]);
    git(&upstream, &["commit", "-q", "-m", "a change of the app"]);
    git(scratch.path(), &["clone", "-q", "upstream", "checkout"]);
    git(&upstream, &["rev-parse", "--short=8", "HEAD"])
        .trim()
        .to_string()
}

/// The PATH of ci/run.sh's stand-ins: cargo and npm whose bodies are
/// `cargo` and `npm`, the Mac an M5, ssh appending its lines to the
/// scratch's results log or reading it; the real node and git.
fn ci_path(scratch: &Scratch, cargo: &str, npm: &str) -> String {
    stand_ins(
        scratch,
        &[
            ("cargo", cargo),
            ("npm", npm),
            ("cargo-nextest", "exit 0"),
            ("cargo-audit", "exit 0"),
            ("sysctl", "echo 'Apple M5 Pro'"),
            (
                "ssh",
                &format!(
                    "case \"$2\" in\n  *'>>'*) cat >> '{0}/results.log' ;;\n  *) cat '{0}/results.log' ;;\nesac",
                    scratch.str()
                ),
            ),
        ],
    )
}

/// ci/run.sh as the docs launch it: the hash's own copy, by the Mac's own
/// bash, from the checkout, `args` its words (the hash first).
fn ci_launch(scratch: &Scratch, args: &[&str], path: &str) -> Output {
    ci_command(scratch, args, path)
        .output()
        .expect("the copy of ci/run.sh runs")
}

/// `ci_launch`'s command, not yet started.
fn ci_command(scratch: &Scratch, args: &[&str], path: &str) -> Command {
    let checkout = scratch.path().join("checkout");
    let copy = scratch.write(
        "run-copy.sh",
        &git(&checkout, &["show", &format!("{}:ci/run.sh", args[0])]),
    );
    let mut command = Command::new("/bin/bash");
    command
        .arg(copy)
        .args(args)
        .current_dir(checkout)
        .env("PATH", path)
        .env("HOME", scratch.path())
        .env("E2E_RESULTS_LOG", "results.log")
        .env("CI_LOCK_POLL", "1")
        .env("CARGO_TARGET_DIR", CALLERS_TARGET)
        .env_remove("CI_BRANCH")
        .stdin(Stdio::null());
    command
}

/// ci/run.sh launched at the checkout's branch with `flags`, `cargo` and
/// `npm` its stand-ins' bodies: the hash, and what the run did.
fn ci_run(scratch: &Scratch, cargo: &str, npm: &str, flags: &[&str]) -> (String, Output) {
    let hash = ci_checkout(scratch);
    let path = ci_path(scratch, cargo, npm);
    let args: Vec<&str> = [hash.as_str(), "e9t1-words"]
        .into_iter()
        .chain(flags.iter().copied())
        .collect();
    let ran = ci_launch(scratch, &args, &path);
    (hash, ran)
}

/// Where the run at `hash` kept its outputs, as the runner names it.
fn ci_out(scratch: &Scratch, hash: &str) -> String {
    let checkout = fs::canonicalize(scratch.path().join("checkout")).expect("the checkout");
    format!("{}/target/ci/{hash}", checkout.display())
}

/// The runs at a hash, green, launched from its own copy: the hash
/// fetched and checked out, the suite, the lint, the app's tests (the
/// branch changed src-tauri/ since it left main) and the advisories, a
/// line each in the results log's shape, only accepted advisories left;
/// each output kept in target/ci/<hash>/, the lock let go.
#[test]
fn the_runs_at_a_hash_log_a_line_each() {
    let scratch = Scratch::new("ci-green");
    let (hash, ran) = ci_run(
        &scratch,
        "case \"$1:$PWD\" in\n  nextest:*/src-tauri) echo '     Summary [   1.000s] 3 tests run: 3 passed, 0 skipped' ;;\n  nextest:*) echo '     Summary [   2.000s] 10 tests run: 10 passed (1 flaky), 0 skipped' ;;\n  audit:*) echo '{\"vulnerabilities\":{\"list\":[]},\"warnings\":{}}' ;;\nesac",
        "case \"$1\" in\n  run) echo 'ℹ pass 4'; echo 'ℹ fail 0' ;;\n  audit) echo '{\"vulnerabilities\":{\"old-package\":{\"via\":[{\"source\":1,\"name\":\"old-package\",\"url\":\"https://github.com/advisories/GHSA-gggg-hhhh-iiii\"}]}}}' ;;\nesac",
        &[],
    );
    assert!(ran.status.success(), "{}{}", stdout(&ran), stderr(&ran));
    assert_eq!(
        logged(&scratch),
        [
            format!("{hash} e9t1-words suite M5 green: 9 passed, 1 flaky, 0 failed"),
            format!("{hash} e9t1-words lint M5 green: 4 passed, 0 flaky, 0 failed"),
            format!("{hash} e9t1-words app M5 green: 3 passed, 0 flaky, 0 failed"),
            format!("{hash} e9t1-words advisories M5 green: accepted alone"),
        ]
    );
    let out = ci_out(&scratch, &hash);
    assert!(
        read(&format!("{out}/advisories.txt")).contains("npm: accepted GHSA-gggg-hhhh-iiii"),
        "the advisories' output kept by hash"
    );
    let checkout = scratch.path().join("checkout");
    assert_eq!(
        git(&checkout, &["rev-parse", "--short=8", "HEAD"]).trim(),
        hash
    );
    assert!(
        !checkout.join("target/ci/run.pid").exists(),
        "the lock let go"
    );
    assert_eq!(
        verdict(&checkout, &hash),
        "green: suite, lint, app, advisories",
        "the verdict marked on the hash"
    );
}

/// The app's tests run where the branch changed a file outside the app's
/// folder that they read (ci/lib.sh's `ci_app_sources`, here production's
/// config), and not where it changed another one: a branch from main
/// with that file alone, then one with a file no app test reads.
#[test]
fn the_apps_tests_run_where_a_file_they_read_changed() {
    let scratch = Scratch::new("ci-app-sources");
    let lib = read("ci/lib.sh");
    assert!(lib.contains("\nci_app_sources=''\n"));
    ci_checkout_with(
        &scratch,
        &lib.replace(
            "\nci_app_sources=''\n",
            "\nci_app_sources='config/production.yaml'\n",
        ),
    );
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let upstream = scratch.path().join("upstream");
    let branch = |name: &str, file: &str| {
        git(&upstream, &["switch", "-q", "-c", name, "main"]);
        scratch.write(&format!("upstream/{file}"), "changed\n");
        git(&upstream, &["add", "."]);
        git(&upstream, &["commit", "-q", "-m", "a change"]);
        git(&upstream, &["rev-parse", "--short=8", "HEAD"])
            .trim()
            .to_string()
    };
    let config = branch("e9t2-config", "config/production.yaml");
    let other = branch("e9t3-other", "README.md");
    git(&scratch.path().join("checkout"), &["fetch", "-q", "origin"]);
    for (hash, name) in [(&config, "e9t2-config"), (&other, "e9t3-other")] {
        let ran = ci_launch(&scratch, &[hash, name], &path);
        assert!(ran.status.success(), "{}{}", stdout(&ran), stderr(&ran));
    }
    let lines = logged(&scratch);
    assert!(
        lines.contains(&format!(
            "{config} e9t2-config app M5 green: 2 passed, 0 flaky, 0 failed"
        )),
        "{lines:?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| line.starts_with(&format!("{other} e9t3-other app "))),
        "{lines:?}"
    );
}

/// Every file outside the app's folder that the app's tests read
/// (`include_str!` leaving src-tauri/) is in ci/lib.sh's `ci_app_sources`,
/// and the list names nothing they do not read.
#[test]
fn the_apps_sources_are_what_its_tests_read() {
    let lib = read("ci/lib.sh");
    let listed: std::collections::BTreeSet<String> = lib
        .split_once("\nci_app_sources='")
        .and_then(|(_, rest)| rest.split_once('\''))
        .map(|(list, _)| list.split_whitespace().map(str::to_owned).collect())
        .expect("ci/lib.sh's ci_app_sources");
    let app = fs::canonicalize("src-tauri").expect("src-tauri");
    let root = fs::canonicalize(".").expect("the root");
    let mut read_outside = std::collections::BTreeSet::new();
    let mut folders = vec![app.clone()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).expect("a folder").flatten() {
            let path = entry.path();
            let name = entry.file_name();
            if path.is_dir() {
                if !matches!(
                    name.to_str(),
                    Some("target" | "gen" | ".tauri" | "node_modules")
                ) {
                    folders.push(path);
                }
                continue;
            }
            if path.extension().is_none_or(|extension| extension != "rs") {
                continue;
            }
            let source = fs::read_to_string(&path).expect("Rust");
            // Wrapped by rustfmt too: `include_str!(` and the path on the
            // next line.
            for rest in source.split("include_str!(").skip(1) {
                let Some((relative, _)) = rest
                    .trim_start()
                    .strip_prefix('"')
                    .and_then(|rest| rest.split_once('"'))
                else {
                    continue;
                };
                let Ok(file) = fs::canonicalize(path.parent().expect("a folder").join(relative))
                else {
                    continue;
                };
                if !file.starts_with(&app) {
                    let inside = file.strip_prefix(&root).expect("inside the repo");
                    read_outside.insert(inside.to_string_lossy().into_owned());
                }
            }
        }
    }
    assert_eq!(listed, read_outside, "ci/lib.sh's ci_app_sources");
}

/// The verdict ci/run.sh marked on `hash` in `repo`: its mark's first line.
fn verdict(repo: &Path, hash: &str) -> String {
    git(repo, &["notes", "--ref=ci", "show", hash])
        .lines()
        .next()
        .unwrap_or_default()
        .to_string()
}

/// A start that fails is one red `run` line, exit 1, and nothing after it
/// (no npm, no output folder): on another Mac, with a tool missing, the
/// checkout with a change, the branch not on origin, the lock that cannot
/// be made. A wrong call, or a hash not fetched, exits 2 with no line.
#[test]
fn a_failed_start_is_one_red_run_line_and_nothing_after_it() {
    let scratch = Scratch::new("ci-start");
    let hash = ci_checkout(&scratch);
    let checkout = scratch.path().join("checkout");
    let npm_ran = scratch.path().join("npm-ran");
    let path = ci_path(
        &scratch,
        "exit 0",
        &format!("touch '{}'", npm_ran.display()),
    );
    let refused = |args: &[&str], path: &str, mac: &str, why: &str| {
        let _ = fs::remove_file(scratch.path().join("results.log"));
        let ran = ci_launch(&scratch, args, path);
        assert_eq!(ran.status.code(), Some(1), "{why}: {}", stderr(&ran));
        assert_eq!(
            logged(&scratch),
            [format!(
                "{hash} {} run {mac} red: did not run: {why}",
                args[1]
            )]
        );
        assert!(!npm_ran.exists(), "{why}: npm ran");
        assert!(
            !checkout.join(format!("target/ci/{hash}")).exists(),
            "{why}: an output folder"
        );
    };

    let on_m1 = stand_ins(&scratch, &[("sysctl", "echo 'Apple M1 Max'")]);
    refused(
        &[&hash, "e9t1-words"],
        &on_m1,
        "M1",
        "on M1, the runs are on M5 (ci/lib.sh)",
    );
    stand_ins(&scratch, &[("sysctl", "echo 'Apple M5 Pro'")]);

    // The Mac's own folders alone beside the stand-ins, node one of them.
    fs::remove_file(scratch.path().join("bin/cargo-audit")).expect("the stand-in");
    stand_ins(&scratch, &[("node", "exit 0")]);
    refused(
        &[&hash, "e9t1-words"],
        &format!("{}/bin:/usr/bin:/bin", scratch.str()),
        "M5",
        "not on the PATH: cargo-audit (a login shell has them: bash -lc)",
    );
    fs::remove_file(scratch.path().join("bin/node")).expect("the stand-in");
    stand_ins(&scratch, &[("cargo-audit", "exit 0")]);

    scratch.write("checkout/src-tauri/.keep", "a change not committed\n");
    refused(
        &[&hash, "e9t1-words"],
        &path,
        "M5",
        "the checkout has changes; run in a checkout of its own",
    );
    git(&checkout, &["checkout", "-q", "--", "."]);

    refused(
        &[&hash, "e9t9-gone"],
        &path,
        "M5",
        &format!("the fetch or the checkout of {hash} failed"),
    );

    let lock_folder = checkout.join("target/ci");
    fs::create_dir_all(&lock_folder).expect("the lock's folder");
    fs::set_permissions(&lock_folder, fs::Permissions::from_mode(0o555)).expect("read-only");
    let lock = fs::canonicalize(&lock_folder).expect("the lock's folder");
    refused(
        &[&hash, "e9t1-words"],
        &path,
        "M5",
        &format!("the lock {}/run.pid could not be taken", lock.display()),
    );
    fs::set_permissions(&lock_folder, fs::Permissions::from_mode(0o755)).expect("writable");

    fs::remove_file(scratch.path().join("results.log")).expect("the last case's log");
    let wrong = ci_launch(&scratch, &[&hash], &path);
    assert_eq!(wrong.status.code(), Some(2), "{}", stderr(&wrong));
    assert!(stderr(&wrong).contains("usage: ci/run.sh <hash> <branch>"));
    let not_fetched = Command::new("/bin/bash")
        .arg(scratch.path().join("run-copy.sh"))
        .args(["0123abcd", "e9t1-words"])
        .current_dir(&checkout)
        .env("PATH", &path)
        .stdin(Stdio::null())
        .output()
        .expect("the copy of ci/run.sh runs");
    assert_eq!(not_fetched.status.code(), Some(2));
    assert!(stderr(&not_fetched).contains("0123abcd is not in"));
    assert!(!scratch.path().join("results.log").exists());
}

/// A run waits while another holds the checkout's lock, then runs: one
/// run a checkout at a time, the next never changing the checkout under
/// the first.
#[test]
fn a_run_waits_on_the_lock_a_live_run_holds() {
    let scratch = Scratch::new("ci-lock");
    let hash = ci_checkout(&scratch);
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    // The holder left to the system, which reaps it, so it ends and goes.
    let holder = Command::new("/bin/sh")
        .args(["-c", "sleep 2 >/dev/null 2>&1 & echo $!"])
        .output()
        .expect("a run that holds the lock");
    scratch.write("checkout/target/ci/run.pid", &stdout(&holder));
    let started = SystemTime::now();
    let ran = ci_launch(&scratch, &[&hash, "e9t1-words", "--no-app"], &path);
    let waited = started.elapsed().unwrap_or_default();
    assert!(ran.status.success(), "{}{}", stdout(&ran), stderr(&ran));
    assert!(
        waited >= Duration::from_millis(1500),
        "ran beside the holder, after {waited:?}"
    );
    assert_eq!(logged(&scratch).len(), 3, "{:?}", logged(&scratch));
}

/// The runs at a hash, red: each runs whatever the one before found; the
/// suite's line names the test that failed, the lint's its exit, the
/// advisories' every id no one accepted (a crate's with its lock), a lock
/// that gave no answer (its errors kept) and an accepted id npm no longer
/// reports, each with its output's file; the app's tests left out on
/// --no-app; the run exits 1.
#[test]
fn a_red_run_names_what_failed_and_the_rest_still_run() {
    let scratch = Scratch::new("ci-red");
    let failing = "        FAIL [   0.010s] (3/10) app::mod requests::home::a_page";
    let (hash, ran) = ci_run(
        &scratch,
        &format!(
            "case \"$1:$4\" in\n  nextest:*) echo '{failing}'; echo '     Summary [   2.000s] 10 tests run: 9 passed, 1 failed, 0 skipped'; echo '{failing}'; exit 100 ;;\n  audit:src-tauri/Cargo.lock) echo 'error: the database could not be fetched' >&2; exit 1 ;;\n  audit:e2e/Cargo.lock) echo '{{\"vulnerabilities\":{{\"list\":[{{\"advisory\":{{\"id\":\"RUSTSEC-2026-0001\"}},\"package\":{{\"name\":\"a-crate\"}}}}]}},\"warnings\":{{}}}}'; exit 1 ;;\n  audit:*) echo '{{\"vulnerabilities\":{{\"list\":[]}},\"warnings\":{{}}}}' ;;\nesac"
        ),
        "case \"$1\" in\n  run) echo '✖ the links are read (1.2ms)'; echo 'ℹ pass 3'; echo 'ℹ fail 1'; echo '✖ failing tests:'; echo '✖ the links are read (1.2ms)'; exit 1 ;;\n  audit) echo '{\"vulnerabilities\":{\"b-package\":{\"via\":[{\"source\":2,\"name\":\"b-package\",\"url\":\"https://github.com/advisories/GHSA-aaaa-bbbb-cccc\"}]}}}'; exit 1 ;;\nesac",
        &["--no-app"],
    );
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    let out = ci_out(&scratch, &hash);
    assert_eq!(
        logged(&scratch),
        [
            format!(
                "{hash} e9t1-words suite M5 red: 9 passed, 0 flaky, 1 failed; app::mod requests::home::a_page ({out}/suite.txt)"
            ),
            format!(
                "{hash} e9t1-words lint M5 red: 3 passed, 0 flaky, 1 failed, exit 1; the links are read ({out}/lint.txt)"
            ),
            format!(
                "{hash} e9t1-words advisories M5 red: src-tauri/Cargo.lock no answer, RUSTSEC-2026-0001 (a-crate) in e2e/Cargo.lock, GHSA-aaaa-bbbb-cccc (b-package); no longer reported, out of .claude/deps.md: GHSA-gggg-hhhh-iiii ({out}/advisories.txt)"
            ),
        ]
    );
    assert!(
        read(&format!("{out}/advisories.txt"))
            .contains("  error: the database could not be fetched"),
        "cargo's errors kept with its lock"
    );
    assert_eq!(
        verdict(&scratch.path().join("checkout"), &hash),
        "red: suite, lint, advisories"
    );
}

/// The hash's npm packages come first: the suite reads them (its Alpine
/// test), so a run whose `npm ci` fails is one red `run` line, its output
/// kept, exit 1, and nothing after it runs, never a suite on the last
/// hash's node_modules.
#[test]
fn a_failed_npm_install_stops_the_run_before_the_suite() {
    let scratch = Scratch::new("ci-npm");
    let ran_marker = scratch.path().join("cargo-ran");
    let (hash, ran) = ci_run(
        &scratch,
        &format!("touch '{}'", ran_marker.display()),
        "case \"$1\" in\n  ci) echo 'npm error network'; exit 1 ;;\nesac",
        &[],
    );
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    let out = ci_out(&scratch, &hash);
    assert_eq!(
        logged(&scratch),
        [format!(
            "{hash} e9t1-words run M5 red: did not run: npm ci failed ({out}/npm.txt)"
        )]
    );
    assert!(
        read(&format!("{out}/npm.txt")).contains("npm error network"),
        "npm's output kept by hash"
    );
    assert!(!ran_marker.exists(), "cargo ran after npm ci failed");
}

/// The cargo stand-in of a green run: the app's 2 tests, the suite's 1,
/// no advisory.
const GREEN_CARGO: &str = "case \"$1:$PWD\" in\n  nextest:*/src-tauri) echo '     Summary [   1.000s] 2 tests run: 2 passed, 0 skipped' ;;\n  nextest:*) echo '     Summary [   1.000s] 1 test run: 1 passed, 0 skipped' ;;\n  audit:*) echo '{\"vulnerabilities\":{\"list\":[]},\"warnings\":{}}' ;;\nesac";

/// The npm stand-in of a green run: the lint's 1 test, the accepted
/// advisory alone.
const GREEN_NPM: &str = "case \"$1\" in\n  run) echo 'ℹ pass 1'; echo 'ℹ fail 0' ;;\n  audit) echo '{\"vulnerabilities\":{\"old-package\":{\"via\":[{\"source\":1,\"name\":\"old-package\",\"url\":\"https://github.com/advisories/GHSA-gggg-hhhh-iiii\"}]}}}' ;;\nesac";

/// The flags: `--no-app` leaves the app's tests out where src-tauri/
/// changed, `--app` runs them where it did not; `--lane <filter>` runs
/// the project's lane (ci/lib.sh's, chrome here) on it, its line the
/// lane's own with the filter named, `--lane all` the whole lane, a lane
/// that says no word a red line; none by default (the other tests'
/// lines). A flag without its value, or one it does not know, exits 2.
#[test]
fn the_flags_choose_the_app_and_the_lane() {
    let scratch = Scratch::new("ci-flags");
    let hash = ci_checkout(&scratch);
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let asked = scratch.path().join("e2e-asked");
    stand_ins(
        &scratch,
        &[(
            "e2e-run",
            &format!(
                "echo \"$@\" > '{}'\ncase \"$2\" in\n  home) mkdir -p target/e2e/chrome; echo 'booted chrome in 3 s' > target/e2e/chrome/boot.txt; echo '== chrome: 3 passed, 0 flaky, 0 failed, 1 skipped' ;;\n  *) exit 1 ;;\nesac",
                asked.display()
            ),
        )],
    );
    let ran = ci_launch(
        &scratch,
        &[&hash, "e9t1-words", "--no-app", "--lane", "home"],
        &path,
    );
    assert!(ran.status.success(), "{}{}", stdout(&ran), stderr(&ran));
    assert_eq!(
        logged(&scratch),
        [
            format!("{hash} e9t1-words suite M5 green: 1 passed, 0 flaky, 0 failed"),
            format!("{hash} e9t1-words lint M5 green: 1 passed, 0 flaky, 0 failed"),
            format!("{hash} e9t1-words advisories M5 green: accepted alone"),
            format!(
                "{hash} e9t1-words chrome M5 green: 3 passed, 0 flaky, 0 failed, 1 skipped; filter home"
            ),
        ]
    );
    assert_eq!(read(asked.to_str().expect("UTF-8")).trim(), "chrome home");

    fs::remove_file(scratch.path().join("results.log")).expect("the first run's log");
    let upstream = scratch.path().join("upstream");
    let main = git(&upstream, &["rev-parse", "--short=8", "main"])
        .trim()
        .to_string();
    let ran = ci_launch(&scratch, &[&main, "main", "--app", "--lane", "all"], &path);
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    let out = ci_out(&scratch, &main);
    assert_eq!(
        logged(&scratch),
        [
            format!("{main} main suite M5 green: 1 passed, 0 flaky, 0 failed"),
            format!("{main} main lint M5 green: 1 passed, 0 flaky, 0 failed"),
            format!("{main} main app M5 green: 2 passed, 0 flaky, 0 failed"),
            format!("{main} main advisories M5 green: accepted alone"),
            format!(
                "{main} main chrome M5 red: did not run, the lane said no word, exit 1 ({out}/chrome.txt)"
            ),
        ]
    );
    assert_eq!(read(asked.to_str().expect("UTF-8")).trim(), "chrome");

    for wrong in [&["--lane"][..], &["--chrome", "all"], &["--nope"]] {
        let args: Vec<&str> = [main.as_str(), "main"]
            .into_iter()
            .chain(wrong.iter().copied())
            .collect();
        let refused = ci_launch(&scratch, &args, &path);
        assert_eq!(refused.status.code(), Some(2), "{wrong:?}");
        assert!(stderr(&refused).contains("usage: ci/run.sh"), "{wrong:?}");
    }
}

/// The lane and the app folder are ci/lib.sh's values, the one block
/// another project changes: a project whose lane is firefox runs it on
/// `--lane`; one with no app leaves the app's tests out though src-tauri/
/// changed, and refuses `--app` (exit 2, no line); one with no lane
/// refuses `--lane` the same.
#[test]
fn the_lane_and_the_app_are_the_blocks_values() {
    let scratch = Scratch::new("ci-values");
    let lib = read("ci/lib.sh");
    assert!(
        lib.contains("\nci_lane=chrome\n") && lib.contains("\nci_app=src-tauri\n"),
        "ci/lib.sh's block names the lane and the app"
    );
    let other = lib
        .replace("\nci_lane=chrome\n", "\nci_lane=firefox\n")
        .replace("\nci_app=src-tauri\n", "\nci_app=''\n");
    let hash = ci_checkout_with(&scratch, &other);
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let asked = scratch.path().join("e2e-asked");
    stand_ins(
        &scratch,
        &[(
            "e2e-run",
            &format!(
                "echo \"$@\" > '{}'\nmkdir -p target/e2e/firefox\necho 'booted firefox in 3 s' > target/e2e/firefox/boot.txt\necho '== firefox: 2 passed, 0 flaky, 0 failed, 0 skipped'",
                asked.display()
            ),
        )],
    );
    let ran = ci_launch(&scratch, &[&hash, "e9t1-words", "--lane", "all"], &path);
    assert!(ran.status.success(), "{}{}", stdout(&ran), stderr(&ran));
    assert_eq!(
        logged(&scratch),
        [
            format!("{hash} e9t1-words suite M5 green: 1 passed, 0 flaky, 0 failed"),
            format!("{hash} e9t1-words lint M5 green: 1 passed, 0 flaky, 0 failed"),
            format!("{hash} e9t1-words advisories M5 green: accepted alone"),
            format!("{hash} e9t1-words firefox M5 green: 2 passed, 0 flaky, 0 failed, 0 skipped"),
        ]
    );
    assert_eq!(read(asked.to_str().expect("UTF-8")).trim(), "firefox");

    let refused = ci_launch(&scratch, &[&hash, "e9t1-words", "--app"], &path);
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    assert!(stderr(&refused).contains("no app in ci/lib.sh"));

    let scratch = Scratch::new("ci-values-no-lane");
    let hash = ci_checkout_with(
        &scratch,
        &lib.replace("\nci_lane=chrome\n", "\nci_lane=''\n"),
    );
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let refused = ci_launch(&scratch, &[&hash, "e9t1-words", "--lane", "all"], &path);
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    assert!(stderr(&refused).contains("no lane in ci/lib.sh"));
    assert!(!scratch.path().join("results.log").exists());
}

/// The suite runs every crate of the workspace, `--workspace`, so a root
/// with no default members leaves none out; the app's tests in its own
/// folder; both built in the checkout's own target/, never the folder a
/// caller's CARGO_TARGET_DIR names.
#[test]
fn the_suite_runs_the_whole_workspace() {
    let scratch = Scratch::new("ci-workspace");
    let asked = scratch.path().join("cargo-asked");
    let (_, ran) = ci_run(
        &scratch,
        &format!(
            "case \"$1\" in nextest) echo \"$* @${{PWD##*/}} ${{CARGO_TARGET_DIR-unset}}\" >> '{}' ;; esac\n{GREEN_CARGO}",
            asked.display()
        ),
        GREEN_NPM,
        &[],
    );
    assert!(ran.status.success(), "{}{}", stdout(&ran), stderr(&ran));
    assert_eq!(
        read(asked.to_str().expect("UTF-8")),
        "nextest run --workspace @checkout unset\nnextest run --no-fail-fast @src-tauri unset\n"
    );
}

/// A CARGO_TARGET_DIR the caller set (an agent's settings name one), as
/// the tests launch the runs with it.
const CALLERS_TARGET: &str = "/a/target/the/caller/set";

/// The scripts that build drop a CARGO_TARGET_DIR the caller set before
/// anything else, so a run's or a lane's builds stay in the checkout's own
/// target/ (`ci/run.sh` and `e2e/full.sh` run with one in their tests too).
#[test]
fn the_runs_and_lanes_drop_a_callers_target_folder() {
    for script in [
        "ci/run.sh",
        "ci/watch.sh",
        "e2e/run.sh",
        "e2e/full.sh",
        "src-tauri/screens.sh",
        "src-tauri/links.sh",
    ] {
        let text = read(script);
        let unset = text.find("\nunset CARGO_TARGET_DIR\n");
        let first_source = text.find("\nsource ");
        assert!(
            unset.is_some() && unset < first_source,
            "{script}: no `unset CARGO_TARGET_DIR` before its first source"
        );
    }
}

/// `--carried-from <hash> <why>`: no tests run, the suite's line carried
/// from an earlier hash a run of its own marked green, the reason in it,
/// the advisories audited afresh, and the carry marked on the hash;
/// refused (exit 1, no line) from a hash not marked green, itself carried
/// or not an ancestor, onto a hash that changes more than docs and tests
/// since (ci/lib.sh's ci_carry_paths) or one a run marked red; red where
/// the advisories are; a wrong call (exit 2) without the reason.
#[test]
fn a_carried_line_comes_from_a_green_run_alone() {
    let scratch = Scratch::new("ci-carried");
    let app = ci_checkout(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    let npm_ran = scratch.path().join("tests-ran");
    let ran = npm_ran.display().to_string();
    let audits = |npm_audit: &str| {
        ci_path(
            &scratch,
            &format!(
                "case \"$1\" in\n  audit) echo '{{\"vulnerabilities\":{{\"list\":[]}},\"warnings\":{{}}}}' ;;\n  *) touch '{ran}' ;;\nesac"
            ),
            &format!("case \"$1\" in\n  audit) echo '{npm_audit}' ;;\n  *) touch '{ran}' ;;\nesac"),
        )
    };
    let carry_path = |_: &Scratch| {
        audits(
            r#"{"vulnerabilities":{"old-package":{"via":[{"source":1,"name":"old-package","url":"https://github.com/advisories/GHSA-gggg-hhhh-iiii"}]}}}"#,
        )
    };
    let main = short(&upstream, "main");
    git(&upstream, &["branch", "-q", "docs-branch", "main"]);
    one_more_commit(&scratch, "docs-branch", "docs/x.md");
    one_more_commit(&scratch, "docs-branch", "tests/x.rs");
    let docs = one_more_commit(&scratch, "docs-branch", "README.md");
    let marked_red = one_more_commit(&scratch, "docs-branch", "docs/y.md");
    // A script moved to a doc's name: its old path is a change of its own.
    git(&upstream, &["switch", "-q", "-c", "moved-branch", "main"]);
    git(&upstream, &["mv", "e2e/run.sh", "run.md"]);
    git(&upstream, &["commit", "-q", "-m", "a move"]);
    let moved = short(&upstream, "HEAD");
    git(&upstream, &["switch", "-q", "--detach"]);
    git(&checkout, &["fetch", "-q", "origin"]);
    let carry = |onto: &str, from: &str, path: &str| {
        ci_launch(
            &scratch,
            &[onto, "docs-branch", "--carried-from", from, "docs", "only"],
            path,
        )
    };
    let refused = |onto: &str, from: &str, why: &str| {
        let ran = carry(onto, from, &carry_path(&scratch));
        assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
        assert!(stderr(&ran).contains(why), "{}", stderr(&ran));
    };

    refused(&docs, &main, "is not marked green");
    assert!(!scratch.path().join("results.log").exists());

    let green_path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    for (hash, branch) in [(&main, "main"), (&app, "e9t1-words")] {
        let green = ci_launch(&scratch, &[hash, branch, "--no-app"], &green_path);
        assert!(green.status.success(), "{}", stderr(&green));
    }
    refused(&app, &main, "changes more than docs and tests since");
    refused(&moved, &main, "e2e/run.sh");
    refused(&docs, &app, "is not an ancestor");
    git(
        &checkout,
        &["notes", "--ref=ci", "add", "-m", "red: suite", &marked_red],
    );
    refused(&marked_red, &main, "is marked red");
    assert_eq!(verdict(&checkout, &marked_red), "red: suite");
    assert_eq!(logged(&scratch).len(), 6, "{:?}", logged(&scratch));

    let path = carry_path(&scratch);
    let ran = carry(&docs, &main[..7], &path);
    assert!(ran.status.success(), "{}{}", stdout(&ran), stderr(&ran));
    let lines = logged(&scratch);
    assert_eq!(lines.len(), 8, "{lines:?}");
    assert_eq!(
        lines[6],
        format!("{docs} docs-branch suite M5 carried: from {main}, docs only")
    );
    assert!(
        lines[7].starts_with(&format!("{docs} docs-branch advisories M5 green: ")),
        "{lines:?}"
    );
    assert!(!npm_ran.exists(), "a carry ran tests");
    assert_eq!(
        verdict(&checkout, &docs),
        format!("green: carried from {main}, docs only")
    );

    refused(&docs, &docs, "is itself carried");
    let wrong = ci_launch(
        &scratch,
        &[&docs, "docs-branch", "--carried-from", &main],
        &path,
    );
    assert_eq!(wrong.status.code(), Some(2), "{}", stderr(&wrong));
    assert_eq!(logged(&scratch).len(), 8, "{:?}", logged(&scratch));

    // An advisory published since: the carry red.
    let new_advisory = audits(
        r#"{"vulnerabilities":{"new-package":{"via":[{"source":2,"name":"new-package","url":"https://github.com/advisories/GHSA-jjjj-kkkk-llll"}]}}}"#,
    );
    let red = carry(&docs, &main, &new_advisory);
    assert_eq!(red.status.code(), Some(1), "{}", stderr(&red));
    assert!(
        logged(&scratch)
            .last()
            .is_some_and(|line| line.contains(" advisories M5 red: ")),
        "{:?}",
        logged(&scratch)
    );
    assert_eq!(
        verdict(&checkout, &docs),
        format!("red: advisories, carried from {main}, docs only")
    );
    assert!(!npm_ran.exists(), "a carry ran tests");
}

/// A lane sent TERM runs its cleanup (`stop`, the EXIT trap): bash runs no
/// EXIT trap on a signal it does not trap, which left the site, the driver
/// and the tests running (the review of 2026-12-11). The lane's own two
/// trap lines, around a stand-in `stop`, while the lane waits on its tests.
#[test]
fn a_lane_sent_term_runs_its_cleanup() {
    let script = read("e2e/run.sh");
    let traps: Vec<&str> = script
        .lines()
        .skip_while(|line| *line != "trap stop EXIT")
        .filter(|line| line.starts_with("trap "))
        .take(2)
        .collect();
    assert_eq!(
        traps,
        ["trap stop EXIT", "trap 'exit 143' INT TERM"],
        "the lane's cleanup trap and its signals' trap"
    );
    let said = run(
        &format!(
            "stop() {{ kill \"$tests\"; echo cleaned; }}\n{}\n(sleep 1; kill -TERM $$) >/dev/null 2>&1 &\nsleep 30 >/dev/null 2>&1 &\ntests=$!\nwait \"$tests\"\necho went on",
            traps.join("\n")
        ),
        &[],
        &[],
    );
    assert_eq!(said.status.code(), Some(143), "{}", stderr(&said));
    assert_eq!(stdout(&said).trim(), "cleaned");
}

/// A TERM in the middle of a run stops its step before the lock goes,
/// never left running beside the next run, and leaves the hash unmarked
/// (exit 130; the review of 2026-12-11).
#[test]
fn a_stopped_run_stops_its_step_first() {
    let scratch = Scratch::new("ci-stopped");
    let hash = ci_checkout(&scratch);
    let checkout = scratch.path().join("checkout");
    let step = scratch.path().join("step.pid");
    let path = ci_path(
        &scratch,
        &format!(
            "case \"$1\" in\n  nextest) echo $$ > '{}'; exec sleep 60 ;;\nesac",
            step.display()
        ),
        GREEN_NPM,
    );
    let run = ci_command(&scratch, &[&hash, "e9t1-words", "--no-app"], &path)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the copy of ci/run.sh starts");
    let alive = |pid: &str| {
        Command::new("kill")
            .args(["-0", pid])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    };
    let mut waited = Duration::ZERO;
    while !step.exists() {
        assert!(waited < Duration::from_secs(30), "the suite never started");
        std::thread::sleep(Duration::from_millis(100));
        waited += Duration::from_millis(100);
    }
    let pid = fs::read_to_string(&step).expect("the step's pid");
    let pid = pid.trim();
    assert!(alive(pid), "the step was not running");

    let stopped = Command::new("kill")
        .args(["-TERM", &run.id().to_string()])
        .status()
        .expect("kill runs");
    assert!(stopped.success());
    let output = run.wait_with_output().expect("the run ends");
    assert_eq!(output.status.code(), Some(130), "{}", stderr(&output));
    assert!(!alive(pid), "the suite left running");
    assert!(
        !checkout.join("target/ci/run.pid").exists(),
        "the lock left behind"
    );
    let marked = Command::new("git")
        .args(["notes", "--ref=ci", "show", &hash])
        .current_dir(&checkout)
        .output()
        .expect("git runs");
    assert!(!marked.status.success(), "a stopped run marked");
}

/// ci/merge.sh's world: `ci_checkout`'s origin `upstream`, left detached
/// as a remote is; the run Mac's
/// checkout `checkout` (ci/lib.sh's `ci_run_repo`); the project's repo
/// `project`, a clone of upstream on main with the task's branch here
/// too. The task's hash.
fn merge_world(scratch: &Scratch) -> String {
    merge_world_with(scratch, &read("ci/lib.sh"))
}

/// `merge_world` with `lib` as its ci/lib.sh: another project's values.
fn merge_world_with(scratch: &Scratch, lib: &str) -> String {
    assert!(lib.contains("\nci_run_repo=Developer/oxisle-ci\n"));
    let hash = ci_checkout_with(
        scratch,
        &lib.replace(
            "\nci_run_repo=Developer/oxisle-ci\n",
            "\nci_run_repo=checkout\n",
        ),
    );
    let upstream = scratch.path().join("upstream");
    git(&upstream, &["switch", "-q", "--detach"]);
    git(scratch.path(), &["clone", "-q", "upstream", "project"]);
    let project = scratch.path().join("project");
    git(&project, &["switch", "-q", "--detach", "origin/main"]);
    git(
        &project,
        &["branch", "-q", "-f", "e9t1-words", "origin/e9t1-words"],
    );
    hash
}

/// `upstream`'s new task branch `branch` from its main, `file` written,
/// fetched into the project's repo as its own branch: its hash.
fn next_task(scratch: &Scratch, branch: &str, file: &str) -> String {
    let upstream = scratch.path().join("upstream");
    let project = scratch.path().join("project");
    git(&upstream, &["branch", "-q", branch, "main"]);
    let hash = one_more_commit(scratch, branch, file);
    git(&upstream, &["switch", "-q", "--detach"]);
    git(&project, &["fetch", "-q", "origin"]);
    git(
        &project,
        &["branch", "-q", "-f", branch, &format!("origin/{branch}")],
    );
    hash
}

/// After a merge the run checkout reads the merged main, as its watcher
/// does (`git fetch origin main`, then main's files). Its origin the
/// project's repo: that repo's main fast-forwarded, checked out nowhere or
/// checked out and clean; checked out with changes, left and said, the
/// merge still done. Its origin a repo of its own (ci_run_origin): main
/// pushed there, the project's own main left as it was.
#[test]
fn a_merge_moves_the_main_the_run_checkout_reads() {
    let scratch = Scratch::new("ci-merge-main");
    let first = merge_world(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    let project = scratch.path().join("project");
    git(&checkout, &["remote", "set-url", "origin", "../project"]);
    git(&project, &["branch", "-q", "main", "origin/main"]);
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let run_and_merge = |hash: &str, branch: &str| {
        git(&checkout, &["fetch", "-q", "origin"]);
        let ran = ci_launch(&scratch, &[hash, branch, "--no-app"], &path);
        assert!(ran.status.success(), "{}", stderr(&ran));
        let merged = merge_sh(&scratch, &[hash, branch, "main"]);
        assert!(merged.status.success(), "{}", stderr(&merged));
        merged
    };
    let watcher_reads = |file: &str| {
        git(&checkout, &["fetch", "-q", "origin", "main"]);
        git(&checkout, &["show", &format!("origin/main:{file}")])
    };

    run_and_merge(&first, "e9t1-words");
    assert_eq!(short(&project, "main"), short(&upstream, "main"));
    assert_eq!(watcher_reads("src-tauri/.keep"), "changed\n");

    let second = next_task(&scratch, "e9t2-words", "second.txt");
    git(&project, &["switch", "-q", "main"]);
    run_and_merge(&second, "e9t2-words");
    assert_eq!(short(&project, "main"), short(&upstream, "main"));
    assert_eq!(git(&project, &["branch", "--show-current"]).trim(), "main");
    assert_eq!(watcher_reads("second.txt"), "e9t2-words second.txt\n");

    let third = next_task(&scratch, "e9t3-words", "third.txt");
    let before = short(&project, "main");
    scratch.write("project/src-tauri/.keep", "a change not committed\n");
    let merged = run_and_merge(&third, "e9t3-words");
    assert!(
        stderr(&merged).contains("main here not moved: ")
            && stderr(&merged).contains("/project has changes"),
        "{}",
        stderr(&merged)
    );
    assert_eq!(short(&project, "main"), before, "a main with changes moved");
    git(&upstream, &["merge-base", "--is-ancestor", &third, "main"]);

    let scratch = Scratch::new("ci-merge-origin");
    let runs = scratch.path().join("runs");
    let lib = read("ci/lib.sh");
    assert!(lib.contains("\nci_run_origin=''\n"));
    let hash = merge_world_with(
        &scratch,
        &lib.replace(
            "\nci_run_origin=''\n",
            &format!("\nci_run_origin='{}'\n", runs.display()),
        ),
    );
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    let project = scratch.path().join("project");
    git(scratch.path(), &["init", "-q", "--bare", "runs"]);
    git(
        &project,
        &[
            "push",
            "-q",
            "../runs",
            "origin/main:refs/heads/main",
            "origin/e9t1-words:refs/heads/e9t1-words",
        ],
    );
    git(&checkout, &["remote", "set-url", "origin", "../runs"]);
    git(&project, &["branch", "-q", "main", "origin/main"]);
    let before = short(&project, "main");
    git(&checkout, &["fetch", "-q", "origin"]);
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let ran = ci_launch(&scratch, &[&hash, "e9t1-words", "--no-app"], &path);
    assert!(ran.status.success(), "{}", stderr(&ran));
    let merged = merge_sh(&scratch, &[&hash, "e9t1-words", "main"]);
    assert!(merged.status.success(), "{}", stderr(&merged));
    assert_eq!(short(&runs, "main"), short(&upstream, "main"));
    git(&checkout, &["fetch", "-q", "origin", "main"]);
    assert_eq!(
        git(&checkout, &["show", "origin/main:src-tauri/.keep"]),
        "changed\n"
    );
    assert_eq!(short(&project, "main"), before, "the project's main moved");
    assert!(
        git(&runs, &["branch", "--list", "e9t1-words"])
            .trim()
            .is_empty(),
        "the merged branch left in the runs' repo"
    );
    git(&checkout, &["fetch", "-q", "--prune", "origin"]);
    assert!(
        git(&checkout, &["branch", "-r", "--list", "origin/e9t1-words"])
            .trim()
            .is_empty(),
        "the run checkout's fetch brought the merged branch back"
    );
}

/// ci/merge.sh with `args`, from the project's repo on an M5, the run
/// Mac: what it did.
fn merge_sh(scratch: &Scratch, args: &[&str]) -> Output {
    let path = stand_ins(scratch, &[("sysctl", "echo 'Apple M5 Pro'")]);
    Command::new("/bin/bash")
        .arg("ci/merge.sh")
        .args(args)
        .current_dir(scratch.path().join("project"))
        .env("PATH", path)
        .env("HOME", scratch.path())
        .env("GIT_AUTHOR_NAME", "test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .stdin(Stdio::null())
        .output()
        .expect("ci/merge.sh runs")
}

/// The short hash of `rev` in `repo`.
fn short(repo: &Path, rev: &str) -> String {
    git(repo, &["rev-parse", "--short=8", rev])
        .trim()
        .to_string()
}

/// ci/merge.sh merges a task's tip whose run marked it green into main,
/// and nothing else (exit 1, one line why): a hash behind the tip, one
/// never run, one marked red, a merge into a branch but main (an epic's
/// branch is none), a branch of no task's shape into main. Merged, the
/// task's branch is gone from the remote, the project's repo and the run
/// Mac's checkout, no worktree left. A wrong call exits 2.
#[test]
fn a_merge_takes_a_green_tip_alone() {
    let scratch = Scratch::new("ci-merge");
    let first = merge_world(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    let project = scratch.path().join("project");
    let refused = |args: &[&str], why: &str| {
        let ran = merge_sh(&scratch, args);
        assert_eq!(ran.status.code(), Some(1), "{why}: {}", stderr(&ran));
        assert!(stderr(&ran).contains(why), "{why}: {}", stderr(&ran));
    };
    let run = |hash: &str, cargo: &str| {
        let path = ci_path(&scratch, cargo, GREEN_NPM);
        git(&checkout, &["fetch", "-q", "origin", "e9t1-words"]);
        ci_launch(&scratch, &[hash, "e9t1-words", "--no-app"], &path)
    };

    assert!(run(&first, GREEN_CARGO).status.success());
    git(&upstream, &["switch", "-q", "e9t1-words"]);
    scratch.write("upstream/src-tauri/.keep", "changed again\n");
    git(&upstream, &["commit", "-q", "-am", "another change"]);
    git(&upstream, &["switch", "-q", "--detach"]);
    let second = short(&upstream, "e9t1-words");
    git(&project, &["fetch", "-q", "origin"]);
    git(
        &project,
        &["branch", "-q", "-f", "e9t1-words", "origin/e9t1-words"],
    );
    let main = short(&upstream, "main");
    refused(
        &[&first, "e9t1-words", "main"],
        &format!("the tip of e9t1-words is {second}"),
    );
    refused(&[&second, "e9t1-words", "main"], "unmarked");
    assert_eq!(run(&second, "exit 1").status.code(), Some(1));
    refused(&[&second, "e9t1-words", "main"], "its verdict is red");
    assert!(run(&second, GREEN_CARGO).status.success());
    refused(
        &[&second, "e9t1-words", "e9-words"],
        "merges go into main alone, not e9-words",
    );
    refused(&[&main, "main", "main"], "only a task's branch");
    assert_eq!(short(&upstream, "main"), main, "a refused merge moved main");
    assert_eq!(
        git(&upstream, &["branch", "--list", "e9-words"]),
        "",
        "an epic's branch made"
    );

    let merged = merge_sh(&scratch, &[&second, "e9t1-words", "main"]);
    assert!(merged.status.success(), "{}", stderr(&merged));
    git(&upstream, &["merge-base", "--is-ancestor", &second, "main"]);
    for repo in [&upstream, &project, &checkout] {
        assert_eq!(
            git(
                repo,
                &[
                    "for-each-ref",
                    "refs/heads/e9t1-words",
                    "refs/remotes/origin/e9t1-words"
                ]
            ),
            "",
            "the task's branch left in {}",
            repo.display()
        );
    }
    assert_eq!(git(&project, &["worktree", "list"]).lines().count(), 1);

    let wrong = merge_sh(&scratch, &[&second, "e9t1-words"]);
    assert_eq!(wrong.status.code(), Some(2), "{}", stderr(&wrong));
}

/// A commit pushed to the task's branch while its merge runs is kept: the
/// branch deleted from the remote only where its tip is still the merged
/// hash (the review of 2026-12-11). The push comes from the remote's own
/// hook, the moment main moves.
#[test]
fn a_merge_keeps_a_commit_pushed_after_its_hash() {
    let scratch = Scratch::new("ci-merge-late");
    let hash = merge_world(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    git(&checkout, &["fetch", "-q", "origin", "e9t1-words"]);
    let ran = ci_launch(&scratch, &[&hash, "e9t1-words", "--no-app"], &path);
    assert!(ran.status.success(), "{}", stderr(&ran));
    scratch.executable(
        "upstream/.git/hooks/post-receive",
        "#!/bin/sh\nwhile read -r _ _ ref; do\n  [ \"$ref\" = refs/heads/main ] || continue\n  late=$(git commit-tree -p refs/heads/e9t1-words -m late 'refs/heads/e9t1-words^{tree}')\n  git update-ref refs/heads/e9t1-words \"$late\"\ndone\n",
    );

    let merged = merge_sh(&scratch, &[&hash, "e9t1-words", "main"]);
    assert!(merged.status.success(), "{}", stderr(&merged));
    git(&upstream, &["merge-base", "--is-ancestor", &hash, "main"]);
    assert!(
        stderr(&merged).contains("e9t1-words left on origin"),
        "{}",
        stderr(&merged)
    );
    assert_eq!(
        git(&upstream, &["log", "-1", "--format=%s", "e9t1-words"]).trim(),
        "late",
        "the late commit's branch deleted"
    );
}

/// The instruction files' branch (`claude-words`) merges into main alone,
/// on the same terms as any: refused while unmarked, marked red, or into
/// another branch; its red mark never covered by a carry from its green
/// parent; merged on a green rerun; then deleted, as a task's.
#[test]
fn the_instruction_files_branch_merges_into_main_alone() {
    let scratch = Scratch::new("ci-merge-claude");
    merge_world(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    let project = scratch.path().join("project");
    let main = short(&upstream, "main");
    git(&upstream, &["switch", "-q", "-c", "claude-words", "main"]);
    scratch.write("upstream/CLAUDE.md", "# Rules\n");
    git(&upstream, &["add", "CLAUDE.md"]);
    git(&upstream, &["commit", "-q", "-m", "Shorter rules"]);
    git(&upstream, &["switch", "-q", "--detach"]);
    let tip = short(&upstream, "claude-words");
    git(&checkout, &["fetch", "-q", "origin", "claude-words"]);
    git(&project, &["fetch", "-q", "origin"]);
    let refused = |args: &[&str], why: &str| {
        let ran = merge_sh(&scratch, args);
        assert_eq!(ran.status.code(), Some(1), "{why}: {}", stderr(&ran));
        assert!(stderr(&ran).contains(why), "{why}: {}", stderr(&ran));
    };

    // The run Mac's notes made first, by main's own green run.
    let green = ci_launch(
        &scratch,
        &[&main, "main", "--no-app"],
        &ci_path(&scratch, GREEN_CARGO, GREEN_NPM),
    );
    assert!(green.status.success(), "{}", stderr(&green));
    refused(&[&tip, "claude-words", "main"], "unmarked");
    let red = ci_launch(
        &scratch,
        &[&tip, "claude-words", "--no-app"],
        &ci_path(&scratch, "exit 1", GREEN_NPM),
    );
    assert_eq!(red.status.code(), Some(1), "{}", stderr(&red));
    refused(&[&tip, "claude-words", "main"], "its verdict is red");
    refused(
        &[&tip, "claude-words", "e9-words"],
        "merges go into main alone",
    );

    let carried = ci_launch(
        &scratch,
        &[
            &tip,
            "claude-words",
            "--carried-from",
            &main,
            "docs",
            "only",
        ],
        &ci_path(&scratch, GREEN_CARGO, GREEN_NPM),
    );
    assert_eq!(carried.status.code(), Some(1), "{}", stderr(&carried));
    assert!(stderr(&carried).contains("is marked red"));
    let rerun = ci_launch(
        &scratch,
        &[&tip, "claude-words", "--no-app"],
        &ci_path(&scratch, GREEN_CARGO, GREEN_NPM),
    );
    assert!(rerun.status.success(), "{}", stderr(&rerun));
    let merged = merge_sh(&scratch, &[&tip, "claude-words", "main"]);
    assert!(merged.status.success(), "{}", stderr(&merged));
    git(&upstream, &["merge-base", "--is-ancestor", &tip, "main"]);
    for repo in [&upstream, &project, &checkout] {
        assert_eq!(
            git(
                repo,
                &[
                    "for-each-ref",
                    "refs/heads/claude-words",
                    "refs/remotes/origin/claude-words"
                ]
            ),
            "",
            "the instruction files' branch left in {}",
            repo.display()
        );
    }
}

/// ci/watch.sh as launchd runs it: main's copy, from the run Mac's
/// checkout, `power` the first line `pmset -g batt` prints: what it did.
fn watch_sh(scratch: &Scratch, path: &str, power: &str) -> Output {
    stand_ins(scratch, &[("pmset", &format!("echo \"{power}\""))]);
    let checkout = scratch.path().join("checkout");
    git(&checkout, &["fetch", "-q", "origin"]);
    let copy = scratch.write(
        "watch-copy.sh",
        &git(&checkout, &["show", "origin/main:ci/watch.sh"]),
    );
    Command::new("/bin/bash")
        .arg(copy)
        .arg("origin/main")
        .current_dir(checkout)
        .env("PATH", path)
        .env("HOME", scratch.path())
        .env("E2E_RESULTS_LOG", "results.log")
        .env("CI_LOCK_POLL", "1")
        .env("CARGO_TARGET_DIR", CALLERS_TARGET)
        // Its copies of ci/run.sh here: two tests' tips can share a hash.
        .env("TMPDIR", scratch.path())
        .env_remove("CI_BRANCH")
        .stdin(Stdio::null())
        .output()
        .expect("the copy of ci/watch.sh runs")
}

/// `upstream`'s branch `branch` one commit on, `file` written: its hash.
fn one_more_commit(scratch: &Scratch, branch: &str, file: &str) -> String {
    let upstream = scratch.path().join("upstream");
    git(&upstream, &["switch", "-q", branch]);
    scratch.write(&format!("upstream/{file}"), &format!("{branch} {file}\n"));
    git(&upstream, &["add", "."]);
    git(&upstream, &["commit", "-q", "-m", "one more"]);
    short(&upstream, "HEAD")
}

/// A push starts its run: each pass of ci/watch.sh runs the oldest task's
/// tip with no verdict, from its own copy of ci/run.sh, once. Nothing on
/// battery, nothing while a run holds the lock, nothing on another Mac;
/// never main's tip nor a branch of no task's shape (an old epic's); a
/// start that fails is not tried again.
#[test]
fn a_push_starts_its_run_once() {
    let scratch = Scratch::new("ci-watch");
    let hash = ci_checkout(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    // Main's daily audit done today: its own test is below.
    scratch.write("checkout/target/ci/advisories-day.txt", &today());
    git(&upstream, &["switch", "-q", "-c", "e9-words", "main"]);
    one_more_commit(&scratch, "e9-words", "epic.txt");
    git(&upstream, &["switch", "-q", "e9t1-words"]);
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let ac = "Now drawing from 'AC Power'";
    let said = |ran: &Output| {
        assert!(ran.status.success(), "{}", stderr(ran));
        assert!(!stdout(ran).contains("e9-words:"), "{}", stdout(ran));
        stdout(ran)
    };

    let ran = watch_sh(&scratch, &path, "Now drawing from 'Battery Power'");
    assert!(said(&ran).contains("on battery: nothing started"));
    assert!(!scratch.path().join("results.log").exists());

    let ran = said(&watch_sh(&scratch, &path, ac));
    assert!(
        ran.contains(&format!("{hash} e9t1-words: run started"))
            && ran.contains(&format!("{hash} e9t1-words: run ended, exit 0")),
        "{ran}"
    );
    assert_eq!(logged(&scratch).len(), 4, "{:?}", logged(&scratch));
    assert!(verdict(&checkout, &hash).starts_with("green: "));
    assert_eq!(
        said(&watch_sh(&scratch, &path, ac)),
        "",
        "a marked tip run again"
    );

    let next = one_more_commit(&scratch, "e9t1-words", "next.txt");
    scratch.write("checkout/src-tauri/.keep", "a change not committed\n");
    let ran = said(&watch_sh(&scratch, &path, ac));
    assert!(
        ran.contains(&format!("{next} e9t1-words: run ended, exit 1")),
        "{ran}"
    );
    assert_eq!(
        logged(&scratch).last().map(String::as_str),
        Some(
            format!("{next} e9t1-words run M5 red: did not run: the checkout has changes; run in a checkout of its own")
                .as_str()
        )
    );
    assert_eq!(
        said(&watch_sh(&scratch, &path, ac)),
        "",
        "a failed start tried again"
    );
    git(&checkout, &["checkout", "-q", "--", "."]);

    let third = one_more_commit(&scratch, "e9t1-words", "third.txt");
    let holder = Command::new("/bin/sh")
        .args(["-c", "sleep 5 >/dev/null 2>&1 & echo $!"])
        .output()
        .expect("a run that holds the lock");
    scratch.write("checkout/target/ci/run.pid", &stdout(&holder));
    assert_eq!(
        said(&watch_sh(&scratch, &path, ac)),
        "",
        "started beside a run"
    );
    fs::remove_file(checkout.join("target/ci/run.pid")).expect("the lock");

    let on_m1 = stand_ins(&scratch, &[("sysctl", "echo 'Apple M1 Max'")]);
    let ran = said(&watch_sh(&scratch, &on_m1, ac));
    assert!(ran.contains("the runs are on M5: nothing started"), "{ran}");
    assert!(!ran.contains(&third), "{ran}");
}

/// Today's date as `date` writes the daily audit's day.
fn today() -> String {
    let date = Command::new("date")
        .arg("+%Y-%m-%d")
        .output()
        .expect("date runs");
    format!("{}\n", stdout(&date).trim())
}

/// A pass of ci/watch.sh that starts no run audits main's advisories, the
/// day's first such pass alone: at main's tip in a worktree of its own,
/// removed after, one line in the log (`main advisories`, green or red),
/// no mark on main. Never on a pass that starts a run, on battery, or
/// while a run holds the lock.
#[test]
fn a_quiet_main_is_audited_once_a_day() {
    let scratch = Scratch::new("ci-watch-daily");
    let task = ci_checkout(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    let main = short(&upstream, "main");
    let ac = "Now drawing from 'AC Power'";
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let daily = "checkout/target/ci/advisories-day.txt";

    let ran = watch_sh(&scratch, &path, "Now drawing from 'Battery Power'");
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert!(!stdout(&ran).contains("advisories"), "{}", stdout(&ran));

    let ran = watch_sh(&scratch, &path, ac);
    assert!(
        stdout(&ran).contains(&format!("{task} e9t1-words: run ended, exit 0"))
            && !stdout(&ran).contains(" main advisories "),
        "{}",
        stdout(&ran)
    );
    let before = logged(&scratch).len();

    let ran = watch_sh(&scratch, &path, ac);
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        logged(&scratch)[before..],
        [format!("{main} main advisories M5 green: accepted alone")],
        "{}",
        stdout(&ran)
    );
    assert_eq!(
        read(scratch.path().join(daily).to_str().expect("UTF-8")),
        today()
    );
    assert!(!checkout.join("target/ci/advisories-main").exists());
    let marked = Command::new("git")
        .args(["notes", "--ref=ci", "show", &main])
        .current_dir(&checkout)
        .output()
        .expect("git runs");
    assert!(!marked.status.success(), "main marked: {}", stdout(&marked));

    assert_eq!(
        stdout(&watch_sh(&scratch, &path, ac)),
        "",
        "audited twice a day"
    );

    scratch.write(daily, "2000-01-01\n");
    let holder = Command::new("/bin/sh")
        .args(["-c", "sleep 5 >/dev/null 2>&1 & echo $!"])
        .output()
        .expect("a run that holds the lock");
    scratch.write("checkout/target/ci/run.pid", &stdout(&holder));
    assert_eq!(
        stdout(&watch_sh(&scratch, &path, ac)),
        "",
        "audited beside a run"
    );
    fs::remove_file(checkout.join("target/ci/run.pid")).expect("the lock");

    let red = ci_path(
        &scratch,
        "case \"$1\" in\n  audit) echo '{\"vulnerabilities\":{\"list\":[{\"advisory\":{\"id\":\"RUSTSEC-2026-0001\"},\"package\":{\"name\":\"a-crate\"}}]},\"warnings\":{}}'; exit 1 ;;\nesac",
        GREEN_NPM,
    );
    let ran = watch_sh(&scratch, &red, ac);
    assert!(ran.status.success(), "{}", stderr(&ran));
    let last = logged(&scratch).last().cloned().unwrap_or_default();
    assert!(
        last.starts_with(&format!(
            "{main} main advisories M5 red: RUSTSEC-2026-0001 (a-crate) in Cargo.lock"
        )),
        "{last}"
    );
}

/// A browser change (a path in ci/lib.sh's ci_browser_paths) is green only
/// with its own lane run: without the hash's ci-lane note, or with one that
/// says `none`, a red line that says how to name its tests; with a filter,
/// the lane runs on it and the red line goes.
#[test]
fn a_browser_change_is_green_only_with_its_lane() {
    let scratch = Scratch::new("ci-browser");
    ci_checkout(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    let hash = one_more_commit(&scratch, "e9t1-words", "style/site.css");
    git(&checkout, &["fetch", "-q", "origin"]);
    let asked = scratch.path().join("e2e-asked");
    stand_ins(
        &scratch,
        &[(
            "e2e-run",
            &format!(
                "echo \"$@\" > '{}'\nmkdir -p target/e2e/chrome\necho 'booted chrome in 3 s' > target/e2e/chrome/boot.txt\necho '== chrome: 2 passed, 0 flaky, 0 failed, 0 skipped'",
                asked.display()
            ),
        )],
    );
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);

    let ran = ci_launch(&scratch, &[&hash, "e9t1-words", "--no-app"], &path);
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    assert_eq!(
        logged(&scratch).last().map(String::as_str),
        Some(
            format!("{hash} e9t1-words chrome M5 red: a browser change, its lane not run: name its tests, git notes --ref=ci-lane add -m '<part of a test's name>' {hash}")
                .as_str()
        )
    );
    assert!(verdict(&checkout, &hash).starts_with("red: "));
    assert!(!asked.exists(), "a lane ran with no tests named");

    git(
        &upstream,
        &["notes", "--ref=ci-lane", "add", "-m", "none", &hash],
    );
    let ran = ci_launch(&scratch, &[&hash, "e9t1-words", "--no-app"], &path);
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    assert!(
        logged(&scratch)
            .last()
            .is_some_and(|line| line.contains("chrome M5 red: a browser change, its lane not run")),
        "a `none` note turned a browser change green: {:?}",
        logged(&scratch)
    );
    assert!(!asked.exists(), "a lane ran on a `none` note");

    git(
        &upstream,
        &[
            "notes",
            "--ref=ci-lane",
            "add",
            "-f",
            "-m",
            "swaps::",
            &hash,
        ],
    );
    fs::remove_file(scratch.path().join("results.log")).expect("the first run's log");
    let ran = ci_launch(&scratch, &[&hash, "e9t1-words", "--no-app"], &path);
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        logged(&scratch).last().map(String::as_str),
        Some(
            format!("{hash} e9t1-words chrome M5 green: 2 passed, 0 flaky, 0 failed, 0 skipped; filter swaps::")
                .as_str()
        )
    );
    assert_eq!(
        read(asked.to_str().expect("UTF-8")).trim(),
        "chrome swaps::"
    );
    assert!(verdict(&checkout, &hash).starts_with("green: "));
}

/// A hash's mark keeps every run's lines, a rerun of a part and filter in
/// place of its earlier line: a run by hand of another filter leaves a
/// browser change waiting for its lane note's filter, which the watcher
/// then runs (the app's tests too, its folder changed on this branch); a
/// red filter stays red under a later green one until it runs green
/// itself.
#[test]
fn a_hash_s_mark_keeps_every_run_s_lines() {
    let scratch = Scratch::new("ci-marks");
    ci_checkout(&scratch);
    let upstream = scratch.path().join("upstream");
    let checkout = scratch.path().join("checkout");
    // Main's daily audit done today: the watcher runs the task alone.
    scratch.write("checkout/target/ci/advisories-day.txt", &today());
    let hash = one_more_commit(&scratch, "e9t1-words", "style/site.css");
    git(
        &upstream,
        &["notes", "--ref=ci-lane", "add", "-m", "alpha", &hash],
    );
    git(&checkout, &["fetch", "-q", "origin"]);
    let failing = scratch.path().join("failing");
    stand_ins(
        &scratch,
        &[(
            "e2e-run",
            &format!(
                "mkdir -p target/e2e/chrome\necho 'booted chrome in 3 s' > target/e2e/chrome/boot.txt\nif grep -qx \"$2\" '{}' 2>/dev/null; then echo '== chrome: 0 passed, 0 flaky, 1 failed, 0 skipped'; else echo '== chrome: 1 passed, 0 flaky, 0 failed, 0 skipped'; fi",
                failing.display()
            ),
        )],
    );
    let path = ci_path(&scratch, GREEN_CARGO, GREEN_NPM);
    let run = |filter: &str| {
        ci_launch(
            &scratch,
            &[&hash, "e9t1-words", "--no-app", "--lane", filter],
            &path,
        )
    };

    let ran = run("beta");
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        verdict(&checkout, &hash),
        "waiting: suite, lint, advisories, chrome (beta); the lane note's filter alpha not run"
    );

    fs::write(&failing, "alpha\n").expect("alpha set to fail");
    let ran = watch_sh(&scratch, &path, "Now drawing from 'AC Power'");
    assert!(
        stdout(&ran).contains(&format!("{hash} e9t1-words: run ended, exit 1")),
        "the waiting hash not run: {}{}",
        stdout(&ran),
        stderr(&ran)
    );
    assert_eq!(
        verdict(&checkout, &hash),
        "red: suite, lint, advisories, chrome (beta), app, chrome (alpha)"
    );

    let ran = run("beta");
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert!(
        verdict(&checkout, &hash).starts_with("red: "),
        "a later green filter hid alpha's failure: {}",
        verdict(&checkout, &hash)
    );

    fs::remove_file(&failing).expect("alpha set to pass");
    let ran = run("alpha");
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        verdict(&checkout, &hash),
        "green: suite, lint, advisories, chrome (beta), app, chrome (alpha)"
    );
    let mark = git(&checkout, &["notes", "--ref=ci", "show", &hash]);
    assert_eq!(
        mark.lines()
            .filter(|line| line.contains(" chrome M5 "))
            .count(),
        2,
        "one line a filter: {mark}"
    );
}

/// The watcher's launchd job runs main's copy, in the checkout ci/lib.sh
/// names (`ci_run_repo`, the one value its path copies), every 2 minutes;
/// plutil reads it.
#[test]
fn the_watchers_job_runs_mains_copy_in_the_run_checkout() {
    let plist = read("ci/watch.plist");
    let lib = read("ci/lib.sh");
    let repo = lib
        .lines()
        .find_map(|line| line.strip_prefix("ci_run_repo="))
        .expect("ci/lib.sh names ci_run_repo");
    assert!(
        plist.contains(&format!("cd \"$HOME/{repo}\" &amp;&amp;")),
        "ci/watch.plist runs elsewhere than ci_run_repo"
    );
    assert!(plist.contains("git show origin/main:ci/watch.sh"));
    assert!(plist.contains("<key>StartInterval</key>\n  <integer>120</integer>"));
    let lint = Command::new("plutil")
        .args(["-lint", "ci/watch.plist"])
        .output()
        .expect("plutil runs");
    assert!(lint.status.success(), "{}", stdout(&lint));
}

/// ci/prepare.sh's world: `project`, a repo with ci/prepare.sh, ci/lib.sh
/// and two migrations, beside its development database caught while
/// open: the older migration in the main file, the newest in its WAL
/// alone, as a start leaves it (2026-11-27).
fn prepare_world(scratch: &Scratch) -> PathBuf {
    scratch.write("project/ci/prepare.sh", &read("ci/prepare.sh"));
    scratch.write("project/ci/lib.sh", &read("ci/lib.sh"));
    scratch.write("project/migration/src/lib.rs", "");
    scratch.write("project/migration/src/m20260101_000000_old.rs", "");
    scratch.write("project/migration/src/m20260202_000000_new.rs", "");
    let project = scratch.path().join("project");
    committed(&project);
    let live = scratch.path().join("live");
    fs::create_dir_all(&live).expect("the live folder");
    let sqlite = |statements: &[&str]| {
        let done = Command::new("sqlite3")
            .arg("app_development.sqlite")
            .args(statements)
            .current_dir(&live)
            .output()
            .expect("sqlite3 runs");
        assert!(done.status.success(), "{}", stderr(&done));
    };
    sqlite(&[
        "CREATE TABLE seaql_migrations (version TEXT PRIMARY KEY, applied_at INTEGER NOT NULL);",
        "INSERT INTO seaql_migrations VALUES ('m20260101_000000_old', 1);",
        "PRAGMA journal_mode=WAL;",
    ]);
    sqlite(&[
        "PRAGMA wal_autocheckpoint=0;",
        "INSERT INTO seaql_migrations VALUES ('m20260202_000000_new', 2);",
        ".shell cp app_development.sqlite app_development.sqlite-wal app_development.sqlite-shm ../project/",
    ]);
    project
}

/// ci/prepare.sh from the project's repo, as the maintainer's shell runs
/// it (SQLX_OFFLINE=true, a CARGO_TARGET_DIR of the caller's), its scratch
/// folders under `tmp`, `cargo` the stand-in's body after it notes its
/// call (its settings, its words, the files beside its database): what it
/// did, and the calls.
fn prepare_sh(scratch: &Scratch, cargo: &str, args: &[&str]) -> (Output, String) {
    let calls = scratch.path().join("calls");
    let _ = fs::remove_file(&calls);
    let note = format!(
        "{{ echo \"$SQLX_OFFLINE|$DATABASE_URL|$CARGO_TARGET_DIR|$*\"; ls \"$(dirname \"${{DATABASE_URL#sqlite://}}\")\"; }} >> '{}'",
        calls.display()
    );
    let path = stand_ins(scratch, &[("cargo", &format!("{note}\n{cargo}"))]);
    let tmp = scratch.path().join("tmp");
    fs::create_dir_all(&tmp).expect("the scratch folders' folder");
    let ran = Command::new("/bin/bash")
        .arg("ci/prepare.sh")
        .args(args)
        .current_dir(scratch.path().join("project"))
        .env("PATH", path)
        .env("HOME", scratch.path())
        .env("TMPDIR", &tmp)
        .env("SQLX_OFFLINE", "true")
        .env("CARGO_TARGET_DIR", CALLERS_TARGET)
        .env_remove("DATABASE_URL")
        .stdin(Stdio::null())
        .output()
        .expect("ci/prepare.sh runs");
    (ran, fs::read_to_string(&calls).unwrap_or_default())
}

/// ci/prepare.sh prepares against a copy of the development database
/// with its -wal and -shm, so a migration still in the WAL counts:
/// `cargo sqlx prepare` over every crate's targets, SQLX_OFFLINE=false and
/// DATABASE_URL on its one command, built in ci/lib.sh's folder, the copy
/// gone after. Refused, no prepare, where the copy lacks the newest
/// migration or there is no database; a failed prepare says how the cache
/// comes back; a word after it exits 2.
#[test]
fn the_prepare_reads_a_copy_with_its_wal_and_the_newest_migration() {
    let scratch = Scratch::new("ci-prepare");
    let project = prepare_world(&scratch);
    let tmp = scratch.path().join("tmp");
    let left = || fs::read_dir(&tmp).map(Iterator::count).unwrap_or_default();

    let (ran, calls) = prepare_sh(&scratch, "exit 0", &[]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        stdout(&ran).trim(),
        "ci/prepare.sh: .sqlx/ rewritten from app_development.sqlite at m20260202_000000_new"
    );
    let lines: Vec<&str> = calls.lines().collect();
    let target = fs::canonicalize(&project)
        .expect("the project")
        .join("target/claude");
    let (settings, words) = lines[0].rsplit_once('|').expect("the call's words");
    assert_eq!(
        words,
        "sqlx prepare --workspace -- --workspace --all-targets"
    );
    let (settings, built) = settings.rsplit_once('|').expect("its target folder");
    assert_eq!(built, target.display().to_string());
    let (offline, url) = settings.split_once('|').expect("its database");
    assert_eq!(offline, "false");
    assert!(
        url.starts_with(&format!("sqlite://{}/prepare.", tmp.display()))
            && url.ends_with("/app_development.sqlite"),
        "{url}"
    );
    assert_eq!(
        lines[1..],
        [
            "app_development.sqlite",
            "app_development.sqlite-shm",
            "app_development.sqlite-wal"
        ]
    );
    assert_eq!(left(), 0, "the copy left behind");

    let (ran, calls) = prepare_sh(&scratch, "exit 1", &[]);
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    assert!(stderr(&ran).contains("git checkout -- .sqlx puts the cache back"));
    assert!(!calls.is_empty());
    assert_eq!(left(), 0, "the copy left behind");

    scratch.write("project/migration/src/m20260303_000000_newer.rs", "");
    let (ran, calls) = prepare_sh(&scratch, "exit 0", &[]);
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    assert_eq!(
        stderr(&ran).trim(),
        "ci/prepare.sh: nothing prepared: the copy's newest migration is m20260202_000000_new, migration/src's m20260303_000000_newer: apply it first (a start, or cargo loco db migrate)"
    );
    assert_eq!(calls, "", "prepared without the newest migration");
    assert_eq!(left(), 0, "the copy left behind");

    for side in ["", "-wal", "-shm"] {
        fs::remove_file(project.join(format!("app_development.sqlite{side}")))
            .expect("the database");
    }
    let (ran, calls) = prepare_sh(&scratch, "exit 0", &[]);
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    assert!(stderr(&ran).contains("nothing prepared: no app_development.sqlite"));
    assert_eq!(calls, "");

    let (ran, calls) = prepare_sh(&scratch, "exit 0", &["now"]);
    assert_eq!(ran.status.code(), Some(2), "{}", stderr(&ran));
    assert_eq!(calls, "");
}

/// ci/check.sh's world: `upstream`'s main with ci/check.sh, `lib` as its
/// ci/lib.sh, a Rust file, the browser tests' crate and a stylesheet, its
/// branch `e9t1-words` a Rust change, cloned as `project` on that branch.
fn check_world(scratch: &Scratch, lib: &str) {
    scratch.write("upstream/ci/check.sh", &read("ci/check.sh"));
    scratch.write("upstream/ci/lib.sh", lib);
    scratch.write("upstream/src/lib.rs", "");
    scratch.write("upstream/e2e/src/lib.rs", "");
    scratch.write("upstream/src-tauri/src/lib.rs", "");
    scratch.write("upstream/style/site.css", "");
    let upstream = scratch.path().join("upstream");
    committed(&upstream);
    git(&upstream, &["branch", "-q", "-M", "main"]);
    git(&upstream, &["switch", "-q", "-c", "e9t1-words"]);
    scratch.write("upstream/src/lib.rs", "// a change\n");
    git(&upstream, &["commit", "-q", "-am", "a Rust change"]);
    git(scratch.path(), &["clone", "-q", "upstream", "project"]);
}

/// ci/check.sh from the project's repo, a CARGO_TARGET_DIR of the
/// caller's set, `cargo` the cargo stand-in's body: what it did, and each
/// cargo, npm and shellcheck call with its folder and its target folder;
/// shellcheck finds something where the scratch holds `shellcheck-red`.
fn check_sh(scratch: &Scratch, cargo: &str, args: &[&str]) -> (Output, String) {
    let calls = scratch.path().join("calls");
    let _ = fs::remove_file(&calls);
    let note = format!(
        "echo \"${{0##*/}} $* @${{PWD##*/}} ${{CARGO_TARGET_DIR-unset}}\" >> '{}'",
        calls.display()
    );
    let red = scratch.path().join("shellcheck-red");
    let path = stand_ins(
        scratch,
        &[
            ("cargo", &format!("{note}\n{cargo}")),
            ("npm", &note),
            (
                "shellcheck",
                &format!("{note}\n[ ! -e '{}' ]", red.display()),
            ),
        ],
    );
    let ran = Command::new("/bin/bash")
        .arg("ci/check.sh")
        .args(args)
        .current_dir(scratch.path().join("project"))
        .env("PATH", path)
        .env("HOME", scratch.path())
        .env("CARGO_TARGET_DIR", CALLERS_TARGET)
        .stdin(Stdio::null())
        .output()
        .expect("ci/check.sh runs");
    (ran, fs::read_to_string(&calls).unwrap_or_default())
}

/// ci/check.sh runs fmt's check and both halves' clippy on every change,
/// the browser tests' crate's fmt and clippy in its folder where it
/// changed, the app's in its folder where it changed (its whole
/// workspace), the lint where a stylesheet (or JS) changed, a file not yet
/// committed or new counted; its builds in ci/lib.sh's folder, never the
/// caller's. The first check that fails ends it: one line naming it,
/// exit 1, nothing after. A word after it exits 2.
#[test]
fn the_checks_run_what_the_change_reaches_and_stop_at_the_first_red() {
    let scratch = Scratch::new("ci-check");
    check_world(&scratch, &read("ci/lib.sh"));
    let project = fs::canonicalize(scratch.path().join("project")).expect("the project");
    let target = format!("{}/target/claude", project.display());
    let both_halves = format!(
        "cargo fmt --all -- --check @project {target}\ncargo clippy --workspace --all-targets -- -D warnings @project {target}\ncargo clippy --lib --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings @project {target}\n"
    );

    let (ran, calls) = check_sh(&scratch, "exit 0", &[]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        stdout(&ran).trim(),
        "ci/check.sh: green: fmt clippy clippy-wasm"
    );
    assert_eq!(calls, both_halves);

    scratch.write("project/e2e/src/lib.rs", "// not committed\n");
    scratch.write("project/src-tauri/src/lib.rs", "// not committed\n");
    scratch.write("project/style/new.css", "");
    let (ran, calls) = check_sh(&scratch, "exit 0", &[]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert_eq!(
        stdout(&ran).trim(),
        "ci/check.sh: green: fmt clippy clippy-wasm e2e-fmt e2e-clippy app-fmt app-clippy lint"
    );
    assert_eq!(
        calls,
        format!(
            "{both_halves}cargo fmt --all -- --check @e2e {target}\ncargo clippy --all-targets -- -D warnings @e2e {target}\ncargo fmt --all -- --check @src-tauri {target}\ncargo clippy --workspace --all-targets -- -D warnings @src-tauri {target}\nnpm run lint @project {target}\n"
        )
    );

    let (ran, calls) = check_sh(
        &scratch,
        "case \"$*\" in *--workspace*) exit 1 ;; esac",
        &[],
    );
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    assert_eq!(
        stderr(&ran).trim(),
        format!(
            "ci/check.sh: red at clippy: cargo clippy --workspace --all-targets -- -D warnings ({target}/check/clippy.txt)"
        )
    );
    assert!(!calls.contains("wasm32"), "a check ran after the red one");

    let (wrong, _) = check_sh(&scratch, "exit 0", &["--all"]);
    assert_eq!(wrong.status.code(), Some(2), "{}", stderr(&wrong));
}

/// Where a script changed, committed or new, shellcheck runs over every
/// script, tracked or new, following what each sources (-x), but the ones
/// ci/lib.sh's `ci_shellcheck_skip` names; none where no script changed.
/// A finding is red at `shellcheck`.
#[test]
fn the_scripts_are_shellchecked_where_one_changed() {
    let scratch = Scratch::new("ci-check-shell");
    let lib = read("ci/lib.sh");
    assert!(lib.contains("\nci_shellcheck_skip='ci/lib.sh e2e/lib/site.sh'\n"));
    check_world(&scratch, &lib);
    let project = fs::canonicalize(scratch.path().join("project")).expect("the project");
    let target = format!("{}/target/claude", project.display());

    let (ran, calls) = check_sh(&scratch, "exit 0", &[]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert!(!calls.contains("shellcheck"), "{calls}");

    scratch.write("project/tools/new.sh", "#!/usr/bin/env bash\n");
    let (ran, calls) = check_sh(&scratch, "exit 0", &[]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert!(
        stdout(&ran).trim().ends_with(" shellcheck"),
        "{}",
        stdout(&ran)
    );
    let shellcheck = calls
        .lines()
        .find(|line| line.starts_with("shellcheck "))
        .unwrap_or_default();
    let mut files: Vec<&str> = shellcheck
        .strip_prefix("shellcheck -x -S warning ")
        .and_then(|rest| rest.split(" @").next())
        .unwrap_or_default()
        .split(' ')
        .collect();
    files.sort_unstable();
    assert_eq!(files, ["ci/check.sh", "tools/new.sh"], "{calls}");

    scratch.write("shellcheck-red", "");
    let (ran, _) = check_sh(&scratch, "exit 0", &[]);
    assert_eq!(ran.status.code(), Some(1), "{}", stderr(&ran));
    assert!(
        stderr(&ran)
            .trim()
            .starts_with("ci/check.sh: red at shellcheck: shellcheck -x -S warning ")
            && stderr(&ran)
                .trim()
                .ends_with(&format!("({target}/check/shellcheck.txt)")),
        "{}",
        stderr(&ran)
    );
}

/// A project whose browser half is in crates of its own names them in
/// ci/lib.sh's block, a list: the browser half's clippy runs on each, one
/// `-p` a name; '' on the root's (the test above).
#[test]
fn the_browser_halfs_clippy_takes_its_own_crates() {
    let scratch = Scratch::new("ci-check-wasm");
    let lib = read("ci/lib.sh");
    assert!(lib.contains("\nci_wasm_package=''\n"));
    check_world(
        &scratch,
        &lib.replace(
            "\nci_wasm_package=''\n",
            "\nci_wasm_package='site-ui site'\n",
        ),
    );
    let (ran, calls) = check_sh(&scratch, "exit 0", &[]);
    assert!(ran.status.success(), "{}", stderr(&ran));
    assert!(
        calls.contains(
            "cargo clippy -p site-ui -p site --lib --target wasm32-unknown-unknown --no-default-features --features hydrate -- -D warnings @project "
        ),
        "{calls}"
    );
}

/// A `bin` folder in the scratch with each `(name, body)` a shell program,
/// and the PATH that finds them before the Mac's own.
fn stand_ins(scratch: &Scratch, programs: &[(&str, &str)]) -> String {
    for (name, body) in programs {
        scratch.executable(&format!("bin/{name}"), &format!("#!/bin/sh\n{body}\n"));
    }
    format!(
        "{}/bin:{}",
        scratch.str(),
        std::env::var("PATH").unwrap_or_default()
    )
}

/// scan.sh copied in as `security/scan.sh`, with the site's file it
/// sources, so its root is this folder.
fn with_scan_sh(name: &str) -> Scratch {
    let scratch = Scratch::new(name);
    scratch.write("security/scan.sh", &read("security/scan.sh"));
    scratch.write("e2e/lib/site.sh", &read("e2e/lib/site.sh"));
    scratch
}

/// The copy's scan.sh run by `shell`, `docker` a stand-in of its body,
/// `cargo` one that notes it was asked, `env` added.
fn scan_sh(scratch: &Scratch, shell: &str, docker: &str, env: &[(&str, &str)]) -> Output {
    let asked = scratch.path().join("cargo-asked");
    let path = stand_ins(
        scratch,
        &[
            ("docker", docker),
            ("cargo", &format!("touch '{}'", asked.display())),
        ],
    );
    let mut command = Command::new(shell);
    command
        .arg(scratch.path().join("security/scan.sh"))
        .env("PATH", path)
        .env_remove("E2E_BUILT")
        .stdin(Stdio::null());
    for (key, value) in env {
        command.env(key, value);
    }
    command.output().expect("the copy of scan.sh runs")
}

/// Whether the copy's scan asked for a build, or started its site.
fn scan_started(scratch: &Scratch) -> bool {
    scratch.path().join("cargo-asked").exists()
        || scratch.path().join("target/security/server.log").exists()
}

/// The Mac's own bash 3.2 is refused by the scan with its reason, exit 2,
/// before anything. Shown where `/bin/bash` is older than 4, as on every
/// Mac.
#[test]
fn an_old_bash_is_refused_by_the_scan_before_anything_starts() {
    let Ok(version) = Command::new("/bin/bash")
        .args(["-c", "echo ${BASH_VERSINFO[0]}"])
        .output()
    else {
        return;
    };
    if stdout(&version).trim().parse::<u32>().unwrap_or(0) >= 4 {
        return;
    }
    let scratch = with_scan_sh("scan-old-bash");
    let refused = scan_sh(&scratch, "/bin/bash", "exit 0", &[]);
    assert_eq!(refused.status.code(), Some(2), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("needs bash 4 or newer"),
        "{}",
        stderr(&refused)
    );
    assert!(
        !scratch.path().join("target").exists() && !scan_started(&scratch),
        "something started before the refusal"
    );
}

/// A scanner's image missing from Docker, or the Nuclei templates missing,
/// stops the scan with what is missing and exit 1, before its folder, its
/// build or its site. Docker a stand-in: the Mac's own is never asked.
#[test]
fn the_scan_refuses_without_its_images_or_templates() {
    for (docker, said) in [
        (
            "exit 1",
            "in Docker (docs/prerequisites.md, The security scan)",
        ),
        ("exit 0", "no Nuclei templates at"),
    ] {
        let scratch = with_scan_sh("scan-missing");
        let missing = scratch.path().join("no-templates");
        let refused = scan_sh(
            &scratch,
            bash(),
            docker,
            &[(
                "E2E_NUCLEI_TEMPLATES",
                missing.to_str().expect("a temporary folder in UTF-8"),
            )],
        );
        assert_eq!(
            refused.status.code(),
            Some(1),
            "{said}: {}",
            stderr(&refused)
        );
        assert!(
            stderr(&refused).contains(said),
            "{said}: {}",
            stderr(&refused)
        );
        assert!(
            !scratch.path().join("target").exists() && !scan_started(&scratch),
            "{said}: something started before the refusal"
        );
    }
}

/// A scan whose site's port something else holds stops with the port and
/// exit 1, before its build and its site; held here, unless a scan of the
/// Mac's holds it already.
#[test]
fn the_scan_refuses_a_taken_port_before_its_build() {
    let scratch = with_scan_sh("scan-port");
    let held = std::net::TcpListener::bind(("127.0.0.1", 5181)).ok();
    let refused = scan_sh(
        &scratch,
        bash(),
        "exit 0",
        &[("E2E_NUCLEI_TEMPLATES", scratch.str())],
    );
    drop(held);
    assert_eq!(refused.status.code(), Some(1), "{}", stderr(&refused));
    assert!(
        stderr(&refused).contains("port 5181 is taken"),
        "{}",
        stderr(&refused)
    );
    assert!(
        !scan_started(&scratch),
        "the scan built or started its site over a taken port"
    );
}

/// Every lane's ports, its site's, Mailpit's two, its driver's and an iOS
/// app's WebDriverAgent's, and the scan's three none of them: the scan
/// beside a lane must not stop at its ports, nor answer its tests.
#[test]
fn the_scans_ports_are_none_of_the_lanes() {
    let run_sh = read("e2e/run.sh");
    let numbers: Vec<u16> = run_sh
        .lines()
        .filter_map(|line| {
            let (_, rest) = line.trim().split_once(") n=")?;
            rest.strip_suffix(" ;;")?.parse().ok()
        })
        .collect();
    assert_eq!(
        numbers.len(),
        run_sh_lanes().len(),
        "a lane without its number"
    );
    let base = |name: &str| -> u16 {
        let opening = format!("{name}=$((");
        run_sh
            .lines()
            .filter(|line| !line.trim_start().starts_with('#'))
            .find_map(|line| line.split_once(opening.as_str())?.1.split_once(" + n))"))
            .and_then(|(first, _)| first.parse().ok())
            .unwrap_or_else(|| panic!("run.sh: no `{opening}… + n))` line"))
    };
    let lanes: Vec<u16> = ["site", "smtp", "web", "driver_port", "wda_port"]
        .into_iter()
        .flat_map(|name| {
            let first = base(name);
            numbers.iter().map(move |n| first + n)
        })
        .collect();
    let scan: Vec<u16> = read("security/scan.sh")
        .lines()
        .find(|line| line.starts_with("site=") && line.contains(" smtp="))
        .expect("scan.sh: its ports' line")
        .split_whitespace()
        .map(|pair| {
            pair.split_once('=')
                .and_then(|(_, port)| port.parse().ok())
                .unwrap_or_else(|| panic!("scan.sh: {pair} is no port"))
        })
        .collect();
    assert_eq!(scan.len(), 3, "scan.sh: {scan:?}");
    for port in scan {
        assert!(!lanes.contains(&port), "the scan's port {port} is a lane's");
    }
}

/// Each bucket the scan raises is one config/e2e.yaml reads, so a renamed
/// one cannot leave the attacks refused without a word.
#[test]
fn the_buckets_the_scan_raises_are_the_ones_the_site_reads() {
    let scan = read("security/scan.sh");
    let config = read("config/e2e.yaml");
    let raised: Vec<&str> = scan
        .lines()
        .filter_map(|line| line.strip_prefix("export E2E_")?.split_once("_BURST="))
        .map(|(name, _)| name)
        .collect();
    assert_eq!(raised, ["RATE", "AUTH"], "scan.sh's raised buckets");
    for name in raised {
        assert!(
            config.contains(&format!("get_env(name=\"E2E_{name}_BURST\"")),
            "config/e2e.yaml reads no E2E_{name}_BURST"
        );
    }
}

/// The Python program scan.sh runs at the first `-c '` line at or after
/// the one holding `marker`: the lines after it up to the one that starts
/// with its closing quote, bash's `'\''` read back as a quote.
fn scan_python(marker: &str) -> String {
    let text = read("security/scan.sh");
    let mut lines = text
        .lines()
        .skip_while(|line| !line.contains(marker))
        .skip_while(|line| !line.ends_with("-c '"));
    assert!(lines.next().is_some(), "scan.sh: no Python at `{marker}`");
    let body: Vec<&str> = lines.take_while(|line| !line.starts_with('\'')).collect();
    assert!(!body.is_empty(), "scan.sh: an empty Python at `{marker}`");
    body.join("\n").replace("'\\''", "'") + "\n"
}

/// `program` run by Python with `args`, which must succeed.
fn python(program: &str, args: &[&str]) -> Output {
    let said = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg(program)
        .args(args)
        .output()
        .expect("python3 (Xcode's command line tools)");
    assert!(said.status.success(), "{}", stderr(&said));
    said
}

/// A request's line in the site's log, as tower-http writes it at debug
/// in the request's span (src/middleware/request_log.rs), colours and all.
fn request_line(status: u16, method: &str, path: &str) -> String {
    format!(
        "\x1b[2m2026-12-09T08:42:56.514962Z\x1b[0m \x1b[34mDEBUG\x1b[0m \x1b[1mhttp-request\x1b[0m: \x1b[2mtower_http::trace::on_response\x1b[0m\x1b[2m:\x1b[0m finished processing request \x1b[3mlatency\x1b[0m\x1b[2m=\x1b[0m0 ms \x1b[3mstatus\x1b[0m\x1b[2m=\x1b[0m{status} \x1b[2m\x1b[3mhttp.method\x1b[0m\x1b[2m=\x1b[0m{method} \x1b[3mhttp.path\x1b[0m\x1b[2m=\x1b[0m{path} \x1b[3mhttp.version\x1b[0m\x1b[2m=\x1b[0mHTTP/1.1\n"
    )
}

/// The scan reads the site's own log: the routes that answered, once
/// each, without a miss's 404, a 405 or a file; the 429s; every 5xx; and
/// the signed-out forms no post of the scan reached, a post before the
/// scan (the admin's own sign-up) not counted. The two last fail the run.
#[test]
fn the_scan_reads_the_routes_a_5xx_and_the_unposted_forms_from_the_sites_log() {
    let scratch = Scratch::new("scan-log");
    let log: String = [
        "the server started\n".to_string(),
        request_line(303, "POST", "/register"),
        request_line(200, "GET", "/"),
        request_line(200, "GET", "/?q=scan"),
        request_line(200, "GET", "/pkg/oxisle.js"),
        request_line(404, "GET", "/wp-login.php"),
        request_line(405, "PUT", "/login"),
        request_line(422, "POST", "/login"),
        request_line(429, "POST", "/forgot"),
        request_line(303, "POST", "/reset"),
        request_line(200, "POST", "/verify"),
        request_line(500, "GET", "/search?q=%27"),
    ]
    .concat();
    let path = scratch.write("server.log", &log);
    let program = scan_python("if ! broke=$(python3 -I -c '");
    let said = python(&program, &[path.to_str().expect("UTF-8"), "2"]);
    assert_eq!(stdout(&said).trim(), "3", "{}", stderr(&said));
    assert_eq!(
        stderr(&said).lines().collect::<Vec<_>>(),
        [
            "The routes that answered the scan: 6 (target/security/server.log); 1 requests refused by a bucket (429)",
            "   GET /",
            "   POST /forgot",
            "   POST /login",
            "   POST /register",
            "   POST /reset",
            "   POST /verify",
            "   broke: 500 GET /search?q=%27",
            "   no post from the scan: POST /register",
            "   no post from the scan: POST /verify/resend",
        ]
    );
}

/// Nuclei's findings kept to the site's own port, another port's counted
/// apart: its templates probe the Mac's other ports, where another
/// project's site may answer.
#[test]
fn the_scans_nuclei_findings_are_its_sites_alone() {
    let scratch = Scratch::new("nuclei-findings");
    let found = [
        r#"{"template-id":"ours-by-address","info":{"severity":"low"},"matched-at":"http://host.docker.internal:5181/x"}"#,
        r#"{"template-id":"ours-by-port","info":{"severity":"info"},"matched-at":"host.docker.internal","port":"5181"}"#,
        r#"{"template-id":"elsewhere","info":{"severity":"high"},"matched-at":"http://host.docker.internal:5160/"}"#,
    ]
    .join("\n");
    let path = scratch.write("nuclei.jsonl", &format!("{found}\n"));
    let program = scan_python("# Our site's findings alone");
    let said = python(&program, &[path.to_str().expect("UTF-8"), "5181"]);
    assert_eq!(
        stdout(&said).lines().collect::<Vec<_>>(),
        [
            "Nuclei's findings on the site (target/security/nuclei.jsonl): 2 (1 on other ports, not ours)",
            "   low: ours-by-address http://host.docker.internal:5181/x",
            "   info: ours-by-port host.docker.internal",
        ]
    );
}

/// The scan counts the requests Nuclei lost on the site, from its error
/// log: network errors on the site's own port, never another port's, a
/// template's own complaint, nor the templates whose requests never end
/// their headers; a blank line skipped, no log at all none lost.
#[test]
fn the_scan_counts_the_requests_nuclei_lost_on_the_site() {
    let scratch = Scratch::new("nuclei-lost");
    let errors = [
        r#"{"template":"/templates/http/cves/2023/CVE-2023-34362.yaml","address":"host.docker.internal:5181","error":"cause=\"context deadline exceeded (Client.Timeout exceeded while awaiting headers)\""}"#,
        r#"{"template":"/templates/http/a/b.yaml","input":"http://host.docker.internal:5181","error":"cause=\"i/o timeout\""}"#,
        "",
        r#"{"template":"/templates/http/cves/2019/CVE-2019-12988.yaml","address":"host.docker.internal:5181","error":"cause=\"i/o timeout\""}"#,
        r#"{"template":"/templates/http/c.yaml","address":"host.docker.internal:5160","error":"cause=\"connection refused\""}"#,
        r#"{"template":"CVE-2022-24637","address":"host.docker.internal:5181","error":"cause=\"No parameter 'serializedobj' found.\""}"#,
    ]
    .join("\n");
    let path = scratch.write("nuclei-errors.jsonl", &format!("{errors}\n"));
    let program = scan_python("if ! lost=$(python3 -I -c '");
    let said = python(&program, &[path.to_str().expect("UTF-8"), "5181"]);
    assert_eq!(stdout(&said).trim(), "2", "{}", stderr(&said));
    assert_eq!(
        stderr(&said).lines().collect::<Vec<_>>(),
        [
            "Nuclei lost the site on 2 requests (target/security/nuclei-errors.jsonl)",
            "   CVE-2023-34362.yaml",
            "   b.yaml",
        ]
    );
    let none = scratch.path().join("no-errors.jsonl");
    let said = python(&program, &[none.to_str().expect("UTF-8"), "5181"]);
    assert_eq!(stdout(&said).trim(), "0");
}

/// A forged post judged by what it wants: a refusal a 403 alone, one let
/// through any answer of the form's own, never a 403 or a 5xx; no answer
/// at all fails the run, said so, and is no refusal to find in the log.
/// `curl` a stand-in printing `answer`, failing as curl does where it is
/// `000`.
#[test]
fn a_forged_posts_answer_is_judged_by_what_it_wants() {
    let post = function("security/scan.sh", "post");
    for (want, answer, passes) in [
        ("refused", "403", true),
        ("refused", "200", false),
        ("passed", "200", true),
        ("passed", "403", false),
        ("passed", "500", false),
        ("passed", "000", false),
        ("refused", "000", false),
    ] {
        let scratch = Scratch::new("forged-post");
        let curl = if answer == "000" {
            "printf 000; exit 28".to_string()
        } else {
            format!("printf {answer}")
        };
        let path = stand_ins(&scratch, &[("curl", &curl)]);
        let said = run(
            &format!(
                "own=http://127.0.0.1:5181 refusals=0 failed=0\n{post}\npost \"$1\" \"a forged post\"\necho \"$failed $refusals\""
            ),
            &[want],
            &[("PATH", &path)],
        );
        let case = format!("{want} answered {answer}");
        assert!(said.status.success(), "{case}: {}", stderr(&said));
        let refusals = u8::from(want == "refused" && answer != "000");
        assert_eq!(
            stdout(&said).lines().last(),
            Some(format!("{} {refusals}", u8::from(!passes)).as_str()),
            "{case}: {}",
            stderr(&said)
        );
        if answer == "000" {
            assert!(
                stderr(&said).contains("no answer within 10 s"),
                "{case}: {}",
                stderr(&said)
            );
        }
    }
}

/// ZAP's verdict from its report: a High or a rule the plan FAILs counted,
/// each said so; a rule the plan IGNOREs and a false positive (confidence
/// 0) left out; any other alert shown, failing nothing.
#[test]
fn zaps_alerts_fail_the_run_on_a_high_or_a_failed_rule_alone() {
    let scratch = Scratch::new("zap-verdict");
    let plan = scratch.write(
        "zap.yaml",
        "rules:\n  - {id: 10020, action: FAIL}\n  - {id: 10096, action: IGNORE}\n",
    );
    let alert = |rule: &str, risk: &str, confidence: &str, name: &str| {
        format!(
            r#"{{"pluginid":"{rule}","riskcode":"{risk}","confidence":"{confidence}","name":"{name}","count":"1"}}"#
        )
    };
    let report = format!(
        r#"{{"site":[{{"alerts":[{},{},{},{},{}]}}]}}"#,
        alert("10020", "1", "2", "a failed rule"),
        alert("40012", "3", "2", "a high"),
        alert("10096", "3", "2", "an ignored rule"),
        alert("40014", "3", "0", "a false positive"),
        alert("10021", "1", "2", "a low"),
    );
    let report = scratch.write("zap.json", &report);
    let program = scan_python("alarms=$(python3 -I -c '");
    let said = python(
        &program,
        &[
            report.to_str().expect("UTF-8"),
            plan.to_str().expect("UTF-8"),
        ],
    );
    assert_eq!(stdout(&said).trim(), "2", "{}", stderr(&said));
    let said = stderr(&said);
    let line = |name: &str| {
        said.lines()
            .find(|line| line.contains(name))
            .map(str::trim_end)
    };
    assert_eq!(
        line("a failed rule"),
        Some("   Low: a failed rule [10020] (1) FAILS THE RUN")
    );
    assert_eq!(
        line("a high"),
        Some("   High: a high [40012] (1) FAILS THE RUN")
    );
    assert_eq!(line("a low"), Some("   Low: a low [10021] (1)"));
    assert_eq!(line("an ignored rule"), None);
    assert_eq!(line("a false positive"), None);
}
