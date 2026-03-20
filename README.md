# zwift-whoosh

A lightweight Windows CLI that bridges Zwift BLE controllers to MyWhoosh
via keyboard shortcuts. One small binary, no UI, no framework overhead.

## What it does

```
Zwift Click/Play/Ride  --(BLE)-->  zwift-whoosh  --(Keyboard)-->  MyWhoosh HD
```

- Scans for and auto-connects to Zwift BLE controllers
- Translates button presses to MyWhoosh keyboard shortcuts
- Sends keyboard events directly to the active window (MyWhoosh must be in focus)

**No TCP server, no Link protocol, no phone needed!** This approach uses MyWhoosh's built-in keyboard shortcuts, so it works immediately on Windows without any network configuration.

## Supported devices

| Device | Status |
|--------|--------|
| Zwift Click (v1) | Supported |
| Zwift Play (left + right) | Supported |
| Zwift Ride | Supported |
| Zwift Click V2 | Partial (needs unlock from main app first) |

## Supported MyWhoosh actions

| Zwift Button | MyWhoosh Keyboard Shortcut | Action |
|---|---|---|
| Left shift / paddle / side button | `K` | Gear down |
| Right shift / paddle / side button | `I` | Gear up |
| Left D-pad / navigation | `←` or `A` | Steer left |
| Right D-pad / navigation | `→` or `D` | Steer right |
| Menu / UI toggle | `U` | Toggle minimal UI |
| A button | `7` | Thumbs up emote |
| B button | `Space` | Pause ride |
| Y button | `5` | Elbow flick emote |
| Z button | `6` | Toast emote |

See [MyWhoosh keyboard shortcuts](https://mywhooshinfo.com/blog/mywhoosh-keyboard-shortcuts) for the full list of supported shortcuts.

## Configuration

On startup, the program looks for **`zwift-whoosh.toml`** next to `zwift-whoosh.exe`. If it is missing, a new file is created there with the default bindings (same as the table above).

Edit the TOML to remap actions:

- **Single character** — sends that key (e.g. `"i"`, `"7"`).
- **Named keys** — e.g. `LeftArrow`, `RightArrow`, `Space`, `Escape`, `F11`, `Numpad2` … (see `key_from_string` in `src/config.rs` for supported names).
- **Empty string** `""` — no key is sent for that action.

## Download

Ready-made **Windows x86_64** builds are published on the **Releases** tab of this repository. Each release includes:

- **zwift-whoosh.exe** — portable executable (drop somewhere, run; config is created on first run).
- **zwift-whoosh-windows-x86_64.zip** — same exe in a zip.

To publish a new version, push a tag (e.g. `v0.1.0`); the [Release workflow](.github/workflows/release.yml) builds and uploads the assets.

## Setup (build from source)

### Windows

Install the Rust toolchain, then build with:

```bash
cargo build --release
```

Binary lands at `target/release/zwift-whoosh.exe` (~2-3 MB).

### WSL

If you want to build from WSL, install the Rust toolchain plus the native packages
needed for Linux builds and Windows cross-compiles:

```bash
sudo apt update
sudo apt install pkg-config libdbus-1-dev mingw-w64
rustup component add rustfmt clippy
rustup target add x86_64-pc-windows-msvc
rustup target add x86_64-pc-windows-gnu
```

Then use:

```bash
make build
make release-win
make release-win-gnu
```

`make build` needs `pkg-config` and `libdbus-1-dev` on WSL because the Linux BLE
stack uses `dbus`. `make release-win-gnu` needs `mingw-w64` because it uses the GNU
Windows toolchain.

### Android (optional — for future use)

Android build support is available but not needed for the keyboard-based approach.
The Windows version works directly without any phone setup.

**Install (one-time):**

1. **Android NDK**  
   - **Option A — Android Studio (Windows/Mac):** SDK Manager → SDK Tools → NDK (Side by side). Set `ANDROID_NDK_HOME` to the NDK root (e.g. `~/Android/Sdk/ndk/27.x.x`).  
   - **Option B — Standalone:** [Download the NDK](https://developer.android.com/ndk/downloads), unpack, set `ANDROID_NDK_HOME` to the unpacked folder.  
   - **Option C — WSL / Linux (no Android Studio, no GUI):** There is no NDK apt package. Use the Android command-line tools and install the NDK with `sdkmanager`:

   ```bash
   sudo apt update
   sudo apt install -y openjdk-17-jdk unzip

   # Pick a directory for the SDK (e.g. $HOME/android-sdk)
   export ANDROID_HOME=$HOME/android-sdk
   mkdir -p "$ANDROID_HOME/cmdline-tools"
   cd "$ANDROID_HOME/cmdline-tools"

   # Download command-line tools (Linux "Command line tools only" from the page below;
   # if the URL 404s, use the latest from https://developer.android.com/studio#command-tools)
   wget -q https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip
   unzip -q commandlinetools-linux-11076708_latest.zip
   mv cmdline-tools latest

   export PATH=$PATH:$ANDROID_HOME/cmdline-tools/latest/bin
   yes | sdkmanager --licenses
   sdkmanager --install "ndk;26.1.10909125"
   sdkmanager --install "build-tools;34.0.0" "platforms;android-30" "platforms;android-34"

   # Point to the NDK (must match the version above; or use $(ls "$ANDROID_HOME/ndk" | head -1) if you installed a different version)
   export ANDROID_NDK_HOME=$ANDROID_HOME/ndk/26.1.10909125
   ```

   To see other NDK versions: `sdkmanager --list | grep "ndk;"`.  
   `cargo apk` also needs **build-tools** and a **platform**; the line above installs them. If you already ran the NDK step without that line, run:  
   `sdkmanager --install "build-tools;34.0.0" "platforms;android-30" "platforms;android-34"`.  
   For sideloading, install **platform-tools** (includes `adb`):  
   `sdkmanager "platform-tools"`, then add `$ANDROID_HOME/platform-tools` to your `PATH`.

   Add `ANDROID_HOME` and `ANDROID_NDK_HOME` to your `~/.bashrc` or `~/.profile` so they’re set in every shell.

2. **Rust Android targets and tools:**
   ```bash
   make setup-android
   cargo install cargo-ndk
   cargo install cargo-apk
   ```

3. **Java JDK** (for `cargo apk`): e.g. OpenJDK 17.

4. **Release keystore (one-time, for APK signing):**  
   From the project root, create a keystore (password `android` is already in `Cargo.toml`):
   ```bash
   keytool -genkey -v -keystore android-release.keystore -alias zwift-whoosh -keyalg RSA -keysize 2048 -validity 10000 -storepass android -keypass android -dname "CN=ZwiftWhoosh, OU=Dev, O=Local, L=Local, ST=Local, C=US"
   ```
   The file `android-release.keystore` is gitignored.

**Build:**

- **Native binary only:** `make build-android` → output under `target/android/arm64-v8a/`. You still need a way to run it on the device (e.g. wrapper app or Termux).
- **APK for sideload:** `make apk-android`. Requires the release keystore (step 4 above).
- **Install to phone (command line):** Connect the phone by USB, enable **Developer options** → **USB debugging**, then run `make install-android` (or `adb install -r target/release/apk/*.apk`). Requires `adb` in `PATH` (from `sdkmanager "platform-tools"` and `$ANDROID_HOME/platform-tools` in `PATH`).

## Usage

1. **Start MyWhoosh HD** and make sure it's the active/focused window
2. Run `zwift-whoosh.exe`
3. Turn on your Zwift controller(s)
4. Press buttons on your controllers — they'll send keyboard shortcuts to MyWhoosh

**Important:** MyWhoosh must be the active window (in focus) for keyboard shortcuts to work. The bridge sends keyboard events globally, but games typically only respond to input when they're focused.

For verbose output:

```
set RUST_LOG=debug
zwift-whoosh.exe
```

```powershell
$env:RUST_LOG = "debug"
.\zwift-whoosh.exe
```

## Requirements

- Windows 10+ with Bluetooth LE
- Zwift controller(s) **not** connected to Zwift / Companion / any other BLE app
