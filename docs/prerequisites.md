# Prerequisites

It's all Rust to build and run, no Node.js. Tailwind, wasm-bindgen and
wasm-opt are standalone binaries that cargo-leptos downloads on first use.
Node 24+ runs the checks: the suite itself, whose Alpine test parses every
expression with Alpine's own CSP build (`tests/js/alpine.mjs`), the lint of
the stylesheet and of `public/js/` (`npm run lint`), and
`src-tauri/links.sh`, which reads the app's page with Node's WebSocket.
`npm ci` once, before `cargo test`; npm 11.20+, which holds `.npmrc`'s
two weeks.

Install commands are each tool's own. Your package manager works too.

## 1. Required

| # | Tool | Purpose | Install |
|-----|------|---------|---------|
| 1.1 | **C toolchain** | Linker and system libraries for the native build | Xcode Command Line Tools on macOS (`xcode-select --install`), `build-essential` on Debian/Ubuntu, Visual Studio Build Tools on Windows |
| 1.2 | **Rust**, stable 1.100+ | Compiles both halves. Cargo 1.100 holds the two weeks (`.cargo/config.toml`); Loco 1.3 and Sea-ORM 2.0.4 need 1.94+. `rustup update` keeps stable current | https://rustup.rs |
| 1.3 | **wasm32 target** | Compiles the islands bundle | `rustup target add wasm32-unknown-unknown` |
| 1.4 | **cargo-leptos** 0.3.12 or newer | Builds both halves, runs Tailwind and the live-reload dev loop. 0.3.12 has the two split fixes lazy islands need, taken with `--locked` (`development.md`, "Lazy islands") | `cargo install --locked cargo-leptos --version 0.3.12` |

`clippy` and `rustfmt` come with Rust.

## 2. Optional Cargo Tools

| # | Tool | Purpose | Install |
|-----|------|---------|---------|
| 2.1 | **cargo-watch** | Only for `cargo loco watch`, which reloads just the server. The usual loop is `cargo leptos watch --split -- start` | `cargo install --locked cargo-watch` |
| 2.2 | **cargo-audit** | Scans `Cargo.lock` for known vulnerabilities. CI runs 0.22.2. `.cargo/audit.toml` lists ignored advisories | `cargo install --locked cargo-audit@0.22.2` |
| 2.3 | **cargo-zigbuild**, with Zig and the Linux target | Builds the Linux x86_64 server binary natively, Zig as its linker (`dev-server.md`, `staging.md`, `production.md`) | `brew install zig` (or https://ziglang.org/download/), then `cargo install --locked cargo-zigbuild && rustup target add x86_64-unknown-linux-gnu` |
| 2.4 | **cargo-update** | `cargo install-update -a` updates every cargo tool. Set once to keep sqlx-cli on 0.9.0 and to install nextest and cargo-leptos `--locked` (1.4: its own lock holds the split fix) | `cargo install --locked cargo-update --features vendored-openssl && cargo install-update-config --version "=0.9.0" sqlx-cli && cargo install-update-config --enforce-lock cargo-nextest && cargo install-update-config --enforce-lock cargo-leptos` |
| 2.5 | **loco** | The Loco CLI, only for `loco new` and generators. Not needed here: `cargo loco` is a cargo alias in `.cargo/config.toml` that runs the app binary | `cargo install --locked loco` |
| 2.6 | **cargo-nextest** | One process per test (`cargo nextest run`). `.config/nextest.toml` keeps app-booting tests on one thread | `cargo install --locked cargo-nextest` |
| 2.7 | **cargo-sweep** | Clears old native, wasm32 and Linux builds out of `target/` | `cargo install --locked cargo-sweep` |
| 2.8 | **sea-orm-cli** | Only for `cargo loco db entities`, which regenerates `src/models/_entities/`. `cargo loco doctor` flags it if missing | `cargo install --locked sea-orm-cli` |
| 2.9 | **sqlx-cli** | `cargo sqlx prepare` refreshes the `.sqlx/` query cache after a migration or a new query (`development.md`). 0.9.0, beside the 0.9.1 crate: the cache it writes the crate reads, as every build since 2026-12-01 has; its own move waits for a tools' round | `cargo install --locked sqlx-cli@0.9.0 --no-default-features --features sqlite` |
| 2.10 | **cargo-llvm-cov** | Each file's test coverage (`cargo llvm-cov nextest --summary-only`) | `rustup component add llvm-tools-preview && cargo install --locked cargo-llvm-cov` |
| 2.11 | **cargo-cache** | Shows and trims `~/.cargo`'s downloads (`cargo cache --autoclean`) | `cargo install --locked cargo-cache` |

- **cargo-update without `vendored-openssl` breaks when brew's OpenSSL
  moves on.** It linked `openssl@3`, gone once brew had only `openssl@4`.

## 3. Local Services

| # | Tool | Purpose | Install |
|-----|------|---------|---------|
| 3.1 | **SMTP catcher** | `config/development.yaml` sends mail to `localhost:1025`. Registration and password reset need something listening. Mailpit, MailHog and maildev all default to 1025, with a web inbox on 8025 | `brew install mailpit && brew services start mailpit` on a Mac. Elsewhere `docker run -d -p 1025:1025 -p 8025:8025 axllent/mailpit`, or a native build from https://github.com/axllent/mailpit. Or set `stub: true` under `mailer:` to keep mail in memory. The browser tests need the `mailpit` command on every Mac that runs them: each lane starts its own (`testing.md`) |
| 3.2 | **sqlite3** | Inspect the database files (`app_<env>.sqlite`). `.backup` makes a consistent copy while the app runs | Package manager, or https://sqlite.org/download.html |
| 3.3 | **shellcheck** 0.11.0 | Lints the hand-written scripts (`development.md`, "Lint and Format") | `brew install shellcheck` |

## 4. Downloaded by cargo-leptos

Nothing to install. They land in `~/.cache/cargo-leptos` on the first build.

| # | Tool | Purpose | Pin a version |
|-----|------|---------|---------------|
| 4.1 | **tailwindcss** | Compiles `style/tailwind.css` | `LEPTOS_TAILWIND_VERSION=v4.x.y` |
| 4.2 | **wasm-bindgen** | JS glue for the wasm bundle | matched to the crate in `Cargo.lock` |
| 4.3 | **wasm-opt** | Shrinks the release wasm | `LEPTOS_WASM_OPT_VERSION=version_NNN` |

## 5. On a Server Only

| # | Tool | Purpose |
|-----|------|---------|
| 5.1 | **Caddy** | Reverse proxy with automatic HTTPS in front of Loco (`staging.md`, `production.md`). Not needed locally |

## 6. Editor (VS Code)

| # | Extension | Purpose |
|-----|-----------|---------|
| 6.1 | **rust-analyzer** | Rust language support |
| 6.2 | **Tailwind CSS IntelliSense** (`bradlc.vscode-tailwindcss`) | Class completion, hover previews and its lint inside `view!`, and the stylesheet in its v4 mode. `.vscode/settings.json` sets both up |

`.vscode/extensions.json` recommends both, so VS Code offers them when you
open the folder.

## Browsers

The browser tests (`e2e/run.sh`, `docs/testing.md`) drive Chrome, Edge,
Firefox and Safari through their drivers, Safari on the iOS Simulators and
Chrome on Android emulators, with cargo-nextest (2.6) and bash 4.3 or
newer (`brew install bash`; macOS's own is 3.2).

The desktop lanes' browsers, kept current by `brew upgrade`:

```bash
brew install --cask google-chrome microsoft-edge firefox
```

Chrome's and Edge's drivers: `e2e/run.sh` fetches each itself where it
misses or its major version isn't the browser's, Chrome's into
`~/Library/Caches/chromedriver`, Edge's into
`~/Library/Caches/msedgedriver/<major>`. By hand, only where its fetch
fails.

Chrome's driver, matching it:

```bash
V=$("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --version | awk '{print $3}') && mkdir -p ~/Library/Caches/chromedriver && curl -fsSL "https://storage.googleapis.com/chrome-for-testing-public/$V/mac-arm64/chromedriver-mac-arm64.zip" -o /tmp/chromedriver.zip && unzip -o -q /tmp/chromedriver.zip -d ~/Library/Caches/chromedriver
```

Firefox's driver:

```bash
brew install geckodriver
```

Safari's driver, once; then Safari, Settings, Developer: "Allow remote
automation":

```bash
sudo safaridriver --enable
```

Edge's driver, matching it; it prints its version:

```bash
V=$(defaults read "/Applications/Microsoft Edge.app/Contents/Info.plist" CFBundleShortVersionString) && D=~/Library/Caches/msedgedriver/${V%%.*} && mkdir -p "$D" && curl -sfL -o /tmp/msedgedriver.zip "https://msedgedriver.microsoft.com/$V/edgedriver_mac64_m1.zip" && unzip -oq /tmp/msedgedriver.zip -d "$D" && "$D/msedgedriver" --version
```

- **A driver that no longer matches its browser** fails the session with
  "only supports … version": the next run fetches it again.
- **An Edge `brew upgrade` put in is opened once by hand:**
  `open -a "Microsoft Edge"`, approve the prompt, quit it. Until then
  macOS refuses to start it, and the Edge lane fails with
  `DevToolsActivePort` (2026-10-31).
- **Firefox needs Full Disk Access for the app the run starts from**
  (Terminal, or VS Code): System Settings, Privacy & Security, then a
  restart of that app. Without it: "Could not find profile folder".
- The low bar's Chrome 124 and Firefox 128: `docs/testing.md`, "The Low
  Bar".

### The devices

iPhone and iPad (Xcode from the App Store first).

Xcode's system parts:

```bash
sudo xcode-select -s /Applications/Xcode.app && sudo xcodebuild -license accept && sudo xcodebuild -runFirstLaunch
```

The iOS whose Simulator safaridriver drives (about 8 GB):

```bash
xcodebuild -downloadPlatform iOS -buildVersion 27.2
```

Once after the download, iOS 27.2 as a disk image:

```bash
A=$(grep -l 24B114 /System/Library/AssetsV2/com_apple_MobileAsset_iOSSimulatorRuntime/*.asset/Info.plist | head -1) && xcrun simctl runtime add "$(dirname "$A")"/AssetData/Restore/*.dmg
```

The devices; it lists an "iPhone 18 Pro", an "iPad Pro 13-inch (M5)" and
an "iPad Air 11-inch (M4)":

```bash
xcrun simctl list devices 'iOS 27.2'
```

- **After every Xcode update, `sudo xcodebuild -runFirstLaunch` again.**
  Without Xcode's new parts safaridriver opens no session on any
  Simulator.
- **The runtime must be added as its disk image.** `-downloadPlatform`
  installs a cryptex, on which safaridriver finds "no session hosts".
  `24B114` is iOS 27.2's build: change it with the runtime.

Android (the command-line tools, no Android Studio).

Java 21, the one Gradle needs too, and sdkmanager:

```bash
brew install --cask temurin@21 android-commandlinetools
```

An Android 17 image with Chrome:

```bash
yes | sdkmanager --licenses && sdkmanager "platform-tools" "emulator" "system-images;android-37.0;google_apis_playstore;arm64-v8a"
```

A Pixel 10, once:

```bash
echo no | avdmanager create avd -n android-phone -k "system-images;android-37.0;google_apis_playstore;arm64-v8a" -d pixel_10
```

A Pixel Tablet, once:

```bash
echo no | avdmanager create avd -n android-tablet -k "system-images;android-37.0;google_apis_playstore;arm64-v8a" -d pixel_tablet
```

Chromedriver for the emulator's Chrome, `M` its major version:

```bash
M=145 && V=$(curl -fsSL https://googlechromelabs.github.io/chrome-for-testing/latest-versions-per-milestone.json | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["milestones"][sys.argv[1]]["version"])' $M) && mkdir -p ~/Library/Caches/chromedriver-android/$M && curl -fsSL "https://storage.googleapis.com/chrome-for-testing-public/$V/mac-arm64/chromedriver-mac-arm64.zip" -o /tmp/chromedriver-android.zip && unzip -oq /tmp/chromedriver-android.zip -d ~/Library/Caches/chromedriver-android/$M
```

- `e2e/run.sh` reads the emulator's Chrome version as it boots and fetches
  the chromedriver it misses itself, the line above's way; it names that
  `M` only where the fetch fails. The app's lane reads the webview's
  (`com.google.android.webview`), the same folder.
- **The top bar's Chrome is held for the run:** its lanes turn the Play
  Store on as the emulator boots, wait until Chrome's version holds 30 s
  (90 s at most), then turn it off, so Chrome never moves under a running
  lane and strands its driver. The low bar's Play Store stays off.
- **Emulator 37.2.13 crashes, 37.2.12 holds.** 37.2.13 crashed every lane
  in its own OpenGL layer, on the GPU and in software alike (2026-10-30);
  `e2e/run.sh` refuses it. `sdkmanager --update` brings it back: update the
  rest by name. The way back, Google's own 37.2.12 (build 16428233, about
  400 MB), in place of `emulator/`; it prints `37.2.12.0`:

  ```bash
  S=/opt/homebrew/share/android-commandlinetools && curl -fL -o /tmp/emulator-37.2.12.zip https://dl.google.com/android/repository/emulator-darwin_aarch64-16428233.zip && rm -rf "$S/emulator" && ditto -x -k /tmp/emulator-37.2.12.zip "$S" && rm /tmp/emulator-37.2.12.zip && "$S/emulator/emulator" -version | head -1
  ```

  The zip holds no `package.xml`, so `sdkmanager` may not list it as
  installed afterwards.
- The low bar's iOS 17.5 and Android 15 emulators: `docs/testing.md`,
  "The Low Bar".

### The iOS app's lanes

Appium and its XCUITest driver, which drive the iOS app on its Simulators
(`e2e/run.sh app-ios-27`, `app-ipad-27`, each on iOS 27.2's Simulator
runtime, the newest; safaridriver drives Safari alone):

```bash
npm install -g appium@3.9.0 && appium driver install xcuitest@12.22.8
```

WebDriverAgent, the driver's runner on the Simulator, built for the
installed Xcode; again after every Xcode update (it ends with exit 13
after "TEST BUILD SUCCEEDED", harmless):

```bash
appium driver run xcuitest build-wda --name "iPhone 18 Pro Max"
```

- **The XCUITest driver stays on 12.22.8,** the last for Appium 3: driver
  13 needs Appium 4. The pins are an islands app's on this stack, from
  2026-11-06; newer releases unchecked.
- **WebDriverAgent needs the Xcode of the Simulator's iOS:** an older
  Xcode could not build it for the iOS 27.2 Simulator.
- **The Simulators:** the iPhone 18 Pro Max (`E2E_IPHONE_APP`) and the iPad
  Pro 11-inch (M5) (`E2E_IPAD_APP`), on iOS 27.2 (`E2E_IOS`).
- **The app's build** needs Rust's iOS Simulator target
  (`aarch64-apple-ios-sim`, section 7, "The App").

### The beta bar

The browsers' next releases, beside the installed ones and never over
them, Chrome for Testing and the drivers in `~/Library/Caches/e2e-beta`
(`E2E_BETA`).

Chrome for Testing's Beta and its driver (again for a new Beta; the lane
takes the highest):

```bash
B=~/Library/Caches/e2e-beta && V=$(curl -fsSL https://googlechromelabs.github.io/chrome-for-testing/last-known-good-versions.json | python3 -I -c 'import json,sys; print(json.load(sys.stdin)["channels"]["Beta"]["version"])') && M=${V%%.*} && U=https://storage.googleapis.com/chrome-for-testing-public/$V/mac-arm64 && mkdir -p "$B" && curl -fL -o "$B/c.zip" $U/chrome-mac-arm64.zip && mkdir -p "$B/chrome-$M" && ditto -x -k "$B/c.zip" "$B/chrome-$M" && curl -fL -o "$B/d.zip" $U/chromedriver-mac-arm64.zip && mkdir -p "$B/chromedriver-$M" && ditto -x -k "$B/d.zip" "$B/chromedriver-$M" && rm "$B/c.zip" "$B/d.zip"
```

Edge Beta and its driver (again after an Edge Beta update):

```bash
brew install --cask microsoft-edge@beta && V=$(defaults read "/Applications/Microsoft Edge Beta.app/Contents/Info.plist" CFBundleShortVersionString) && D=~/Library/Caches/e2e-beta/msedgedriver-${V%%.*} && mkdir -p "$D" && curl -fL -o "$D/e.zip" "https://msedgedriver.microsoft.com/$V/edgedriver_mac64_m1.zip" && ditto -x -k "$D/e.zip" "$D" && rm "$D/e.zip"
```

Firefox's Beta in an app of its own:

```bash
brew install --cask firefox@developer-edition
```

Safari's next WebKit, with its own safaridriver:

```bash
brew install --cask safari-technology-preview
```

Its driver, once; then its Settings, Developer: "Allow remote automation":

```bash
sudo "/Applications/Safari Technology Preview.app/Contents/MacOS/safaridriver" --enable
```

- **A new Chrome for Testing asks macOS first** for Bluetooth and the
  local network, and waits frozen until someone clicks Allow on that
  Mac's screen. Run each new version once where someone can click.
- Quit Safari Technology Preview before `safari-beta`, as Safari before
  `safari`.

### The security scan

`security/scan.sh` (`security/README.md`): Docker Desktop (section 7,
the app on Linux), ZAP's image, Nuclei's image and the templates at a
tag, each pinned by the two-week rule (ZAP 2.17.1 qualifies 2026-12-13,
the templates' v10.5.3 2026-12-11).

Over ssh, Docker Hub's pull needs the login keychain unlocked first; it
asks for the Mac's password:

```bash
security -v unlock-keychain ~/Library/Keychains/login.keychain-db
```

The two images by their digests, which `scan.sh` pins too (a tag is
rebuilt in place, ZAP's monthly), then their ids, `9624669db72f` and
`582d5546902e`:

```bash
docker pull ghcr.io/zaproxy/zaproxy:2.17.0@sha256:9624669db72f54d86c4b46a7064518bd9bf79d8c61a4c31befa9923489f328af && docker pull projectdiscovery/nuclei:v3.11.1@sha256:582d5546902e67052097cb2d07296c642d50a1afc5e44623cb038845df9a32eb && docker images --format '{{.Repository}}:{{.Tag}} {{.ID}}' | grep -E 'zaproxy|nuclei'
```

Nuclei's templates at their tag, read by the scan alone
(`E2E_NUCLEI_TEMPLATES` for another folder); prints `v10.5.2`:

```bash
git clone --depth 1 --branch v10.5.2 https://github.com/projectdiscovery/nuclei-templates.git ~/nuclei-templates-v10.5.2 && git -C ~/nuclei-templates-v10.5.2 describe --tags
```

- A new version is a new tag and digest in `security/scan.sh`
  (`zap_image`, `nuclei_image`, `templates`) and here.

## 7. The App

Only for `src-tauri/`. macOS and Windows.

`cargo tauri …`:

```bash
cargo install --locked tauri-cli --version 2.12.4
```

The Windows compiler and linker; `/opt/homebrew/opt/llvm/bin` goes first on
`PATH` for the build:

```bash
brew install llvm lld
```

The Windows target:

```bash
rustup target add x86_64-pc-windows-msvc
```

The Windows SDK, fetched on the first Windows build (about 1 GB):

```bash
cargo install --locked cargo-xwin
```

Linux, built inside Docker (`src-tauri/linux.sh`), from any Mac. Docker
Desktop; start it before the build:

```bash
brew install --cask docker
```

iOS and iPadOS, with Xcode from the App Store.

Xcode's system parts, once and after every Xcode update:

```bash
sudo xcode-select -s /Applications/Xcode.app && sudo xcodebuild -license accept && sudo xcodebuild -runFirstLaunch
```

The iOS Simulator (about 8 GB):

```bash
xcodebuild -downloadPlatform iOS
```

The Xcode project, pods, a real device over USB:

```bash
brew install xcodegen cocoapods ios-deploy libimobiledevice
```

Devices, the Simulator on Apple Silicon and on Intel:

```bash
rustup target add aarch64-apple-ios aarch64-apple-ios-sim x86_64-apple-ios
```

- **After every Xcode update, `-runFirstLaunch` again.** Without Xcode's
  new system parts, `-downloadPlatform` fails on a missing `CoreSimulator`.
- **Xcode 27 has no Simulator app:** its window is DeviceHub
  (`/Applications/Xcode.app/Contents/Applications/DeviceHub.app`).

The iPhone Duo, Apple's foldable, is only on iOS 27.1.

iOS 27.1 beside 27.2 (about 8 GB):

```bash
xcodebuild -downloadPlatform iOS -buildVersion 27.1
```

The Duo, once:

```bash
xcrun simctl create "iPhone Duo" com.apple.CoreSimulator.SimDeviceType.iPhone-Duo com.apple.CoreSimulator.SimRuntime.iOS-27-1
```

Android, with the SDK from `brew install --cask android-commandlinetools`.

The Java Gradle runs on:

```bash
brew install --cask temurin@21
```

The platform, the build tools and the NDK, about 1 GB:

```bash
sdkmanager "platforms;android-37.0" "build-tools;37.0.0" "ndk;30.0.16248370"
```

The Android targets:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
```

The emulators `testing.md` names ("The app on the phones").

adb, the emulator (37.2.12, not 37.2.13: Browsers, the devices), an
Android 17 image:

```bash
yes | sdkmanager --licenses && sdkmanager "platform-tools" "emulator" "system-images;android-37.0;google_apis_playstore;arm64-v8a"
```

A Pixel 10, once (its profile from cmdline-tools 23.0):

```bash
echo no | avdmanager create avd -n android-phone -k "system-images;android-37.0;google_apis_playstore;arm64-v8a" -d pixel_10
```

A Pixel Tablet, once:

```bash
echo no | avdmanager create avd -n android-tablet -k "system-images;android-37.0;google_apis_playstore;arm64-v8a" -d pixel_tablet
```

The phone at half resolution, the same 412×923 CSS layout:

```bash
sed -i '' -e 's/^hw.lcd.width=.*/hw.lcd.width=540/' -e 's/^hw.lcd.height=.*/hw.lcd.height=1212/' -e 's/^hw.lcd.density=.*/hw.lcd.density=210/' ~/.android/avd/android-phone.avd/config.ini
```

The tablet at 1.5× with 4 GB, the same 1280×800 CSS layout:

```bash
sed -i '' -e 's/^hw.ramSize=.*/hw.ramSize=4G/' -e 's/^hw.lcd.width=.*/hw.lcd.width=1920/' -e 's/^hw.lcd.height=.*/hw.lcd.height=1200/' -e 's/^hw.lcd.density=.*/hw.lcd.density=240/' ~/.android/avd/android-tablet.avd/config.ini
```

The app's pictures' own pair (`src-tauri/screens.sh`), at full density so
a camera cutout is its real size; `android-phone-full` is the
`app-android-17` lane's too, on Android 17, the newest:

```bash
echo no | avdmanager create avd -n android-phone-full -k "system-images;android-37.0;google_apis_playstore;arm64-v8a" -d pixel_10 && echo no | avdmanager create avd -n android-tablet-full -k "system-images;android-37.0;google_apis_playstore;arm64-v8a" -d pixel_tablet && sed -i '' 's/^hw.ramSize=.*/hw.ramSize=4G/' ~/.android/avd/android-tablet-full.avd/config.ini
```

Then in the shell's profile (`~/.bash_profile` for bash, `~/.zshrc` for
zsh), and a new terminal:

```bash
export ANDROID_HOME=/opt/homebrew/share/android-commandlinetools   # where Tauri finds the SDK
export NDK_HOME=$ANDROID_HOME/ndk/30.0.16248370                    # and the NDK
export JAVA_HOME=$(/usr/libexec/java_home -v 21)                   # Gradle's Java
export LANG=en_US.UTF-8                                            # CocoaPods' encoding
```

- **Java 21, a long-term release, the one Android builds are tested on:**
  Gradle runs on `JAVA_HOME`. Install `temurin@21` alone: the plain
  `temurin` cask is the newest Java, which nothing here uses.
- **`LANG`:** without a UTF-8 terminal, CocoaPods warns "CocoaPods
  requires your terminal to be using UTF-8 encoding".
- **The first Android build fetches build-tools and platform 36 itself.**
  Nothing to install for them.
- **The emulators are shared with the other apps on this stack,** so
  they're set up one way: `android-phone` and `android-tablet` at half
  density for the browser tests, the `-full` pair for the pictures.
- **Another AVD for a lane:** `e2e/run.sh` reads its name from a
  variable, the names above its defaults: `E2E_AVD_PHONE`
  (`android-phone`), `E2E_AVD_TABLET` (`android-tablet`),
  `E2E_AVD_PHONE_LOW` (`android-phone-low`), `E2E_AVD_TABLET_LOW`
  (`android-tablet-low`), `E2E_AVD_APP` (`android-phone-full`).

## Verify

You're set if this prints the target, cargo-leptos 0.3.12 or newer,
sqlx-cli's and Node's versions, and last "All matched files use Prettier
code style!" from the lint `ci/check.sh` runs:

```bash
rustup target list --installed | grep wasm32 && cargo leptos --version && cargo sqlx --version && node --version && npm run lint
```

## Updates

Rust, clippy, rustfmt:

```bash
rustup update
```

The cargo tools (2.4), cargo-leptos among them:

```bash
cargo install-update -a
```

What brew installed (zig, Mailpit, shellcheck, bash, geckodriver, the
browsers and their betas):

```bash
brew update && brew upgrade
```

When (`docs/decisions.md`, Working):

- **Monthly**, the first Monday: the crates, the tools above, the Android
  SDK (emulator, images, platform tools), Xcode and its Simulators;
  WebDriverAgent built again after Xcode (Browsers, the iOS app's lanes).
- **A release at least two weeks old.** A newer one waits for next month.
  For the crates cargo holds it (`.cargo/config.toml`, cargo 1.100+),
  for npm's packages npm (`.npmrc`, `min-release-age`, npm 11.20+).
- **Security fixes at once**, outside the month: a crate's advisory, macOS.
  A crate's fix under two weeks old lifts cargo's rule on its one command:

  ```bash
  CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE=0 cargo update -p <crate> --precise <version>
  ```

  An npm package's fix under two weeks old, within its dependants'
  ranges, the same way:

  ```bash
  npm update <package> --min-release-age=0
  ```

- **A full `cargo update` fails while a `Cargo.toml` requirement is under
  two weeks old** (a security fix taken early): it waits for that date, or
  runs with the same `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE=0`.
- **A full `cargo update` moves a fix taken early in the lock alone back
  down** (a crate under two weeks old that no `Cargo.toml` names): run
  `cargo audit` after it, and take the fix again on its one command.
- **The development Mac first**, then one Android lane
  (`e2e/run.sh android`), then the test machine.
- **One major upgrade at a time**, each its own commit; the versions within
  a major together.
- **Never while the browser lanes run.**
- **Keep the way back**: the previous emulator build's address before
  `sdkmanager` replaces it (37.2.12's: Browsers, the devices).
- **A workaround goes when its fix is released** and two weeks old, not
  by the month: `/deps-check` says when, from `.claude/deps.md`'s
  Workarounds.
- The desktop browsers update themselves: the beta bar tests the next ones
  first.
