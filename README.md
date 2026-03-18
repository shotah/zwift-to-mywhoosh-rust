# zwift-whoosh

A lightweight Windows CLI that bridges Zwift BLE controllers to MyWhoosh
via the MyWhoosh Link protocol. One small binary, no UI, no framework overhead.

## What it does

```
Zwift Click/Play/Ride  --(BLE)-->  zwift-whoosh  --(TCP/JSON)-->  MyWhoosh
```

- Scans for and auto-connects to Zwift BLE controllers
- Translates button presses to MyWhoosh Link JSON commands
- Runs a TCP server on port 21587 (same protocol as the official MyWhoosh Link app)

**Why it doesn’t work from the PC alone:** MyWhoosh doesn’t discover Link on the LAN. When you use the official Link app on your phone, the **phone** registers its local IP (e.g. `192.168.1.123`) with MyWhoosh’s servers. The **game** (on PC or tablet) then asks those servers “where is this user’s Link?” and gets back the phone’s IP. It connects only to that address. Our bridge on the PC never registers anywhere, so the game has no reason to connect to it and will keep using the phone’s IP. To use this bridge you either run it on the phone (Android build / sideload) so the game still connects to the phone, or use a workaround (manual Link IP in the game if available, or make the PC answer as the phone’s IP). See [troubleshooting/MYWHOOSH_LINK_PROTOCOL.md](troubleshooting/MYWHOOSH_LINK_PROTOCOL.md) for details.

## Supported devices

| Device | Status |
|--------|--------|
| Zwift Click (v1) | Supported |
| Zwift Play (left + right) | Supported |
| Zwift Ride | Supported |
| Zwift Click V2 | Partial (needs unlock from main app first) |

## Supported MyWhoosh actions

| Zwift Button | MyWhoosh Action |
|---|---|
| Left shift / paddle / side button | Gear down |
| Right shift / paddle / side button | Gear up |
| Left D-pad / navigation | Steer left (hold) |
| Right D-pad / navigation | Steer right (hold) |

## Setup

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

### Android (sideload bridge on phone)

Run the bridge on the phone so MyWhoosh (on PC) connects to the phone as Link; the
bridge speaks the Link protocol and forwards BLE controller input.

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

1. Close the official MyWhoosh Link app if running (they share port 21587)
2. Run `zwift-whoosh.exe`
3. Turn on your Zwift controller(s)
4. Open MyWhoosh — it auto-connects to the bridge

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
