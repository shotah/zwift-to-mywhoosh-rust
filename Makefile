# zwift-whoosh — Zwift controller -> MyWhoosh HD bridge
#
# Prerequisites:
#   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
#   rustup component add rustfmt clippy
#
# Cross-compile for Windows from WSL:
#   make setup-cross    (one-time)
#   make release-win    (build .exe)
#
# WSL-friendly GNU cross-compile:
#   make setup-cross-gnu    (one-time)
#   make release-win-gnu    (build .exe)
#
# Native Linux build (only useful for TCP server testing, BLE won't work):
#   make release
#
# Android (sideload bridge on phone so game connects to phone as Link):
#   make setup-android    (one-time: Rust targets)
#   make build-android    (native binary for arm64)
#   make apk-android      (APK; requires lib + android entry, see README)
#
# MyWhoosh Link protocol:
#   TCP server on port 21587. MyWhoosh HD connects as a client.
#   JSON messages like: {"MessageType":"Controls","InGameControls":{"GearShifting":"1"}}

.PHONY: check build release run run-debug run-release fmt lint clean size \
        setup setup-cross setup-cross-gnu setup-android release-win release-win-gnu \
        build-android apk-android install-android help

# ---------- toolchain setup ----------

# One-time: install formatter + linter
setup:
	rustup component add rustfmt clippy

# One-time: add the Windows MSVC cross-compile target (for WSL -> .exe)
setup-cross:
	rustup target add x86_64-pc-windows-msvc

# One-time: add the Windows GNU cross-compile target (better fit for WSL)
setup-cross-gnu:
	rustup target add x86_64-pc-windows-gnu

# One-time: add Android targets (for build-android / apk-android)
setup-android:
	rustup target add aarch64-linux-android armv7-linux-androideabi
	@echo "Also install: Android NDK, cargo-ndk, cargo-apk. See README → Android."

# ---------- build ----------

# Fast type/syntax check — no binary produced
check:
	cargo check

# Debug build (unoptimized, fast compile)
build:
	cargo build

# Optimized release build for the host platform
release:
	cargo build --release

# Cross-compile a Windows .exe from WSL
release-win:
	cargo build --release --target x86_64-pc-windows-msvc

# Cross-compile a Windows .exe from WSL using the GNU toolchain
release-win-gnu:
	cargo build --release --target x86_64-pc-windows-gnu

# Build for Android (arm64). Requires ANDROID_NDK_HOME and cargo-ndk.
build-android:
	cargo ndk -t arm64-v8a -o target/android build --release

# Build an APK for sideload. Requires cargo-apk; builds the lib (cdylib) only.
apk-android:
	cargo apk build --release --lib

# Install the built APK to a device over USB. Requires adb (platform-tools) and a device with USB debugging on.
# Build first: make apk-android (APK lands in target/release/apk/)
install-android:
	@APK=$$(ls target/release/apk/*.apk 2>/dev/null | head -1); \
	if [ -z "$$APK" ]; then echo "No APK found. Run 'make apk-android' first."; exit 1; fi; \
	adb install -r "$$APK"

# ---------- run ----------

# Run debug build with info-level logging
run:
	RUST_LOG=info cargo run

# Run debug build with verbose BLE + protocol logging
run-debug:
	RUST_LOG=debug cargo run

# Run with trace-level logging (very noisy, shows every BLE notification)
run-trace:
	RUST_LOG=trace cargo run

# Run the release binary
run-release:
	RUST_LOG=info cargo run --release

# ---------- code quality ----------

# Format all source files
fmt:
	cargo fmt

# Check formatting without modifying files
fmt-check:
	cargo fmt -- --check

# Run clippy linter (warnings are errors)
lint:
	cargo clippy -- -D warnings

# Format + lint in one shot
qa: fmt lint

# Run all checks that should pass before committing
ci: fmt-check lint check

# ---------- housekeeping ----------

# Remove all build artifacts
clean:
	cargo clean

# Show release binary size
size: release
	@ls -lh target/release/zwift-whoosh* 2>/dev/null | grep -v '\.d$$' || true
	@ls -lh target/x86_64-pc-windows-msvc/release/zwift-whoosh*.exe 2>/dev/null || true
	@ls -lh target/android/*/zwift-whoosh 2>/dev/null || true
	@ls -lh target/release/apk/*.apk 2>/dev/null || true

# Count lines of Rust source
loc:
	@find src -name '*.rs' | xargs wc -l

# Dependency tree
deps:
	cargo tree

# Check for outdated dependencies
outdated:
	cargo install cargo-outdated 2>/dev/null || true
	cargo outdated

# ---------- help ----------

help:
	@echo ""
	@echo "  zwift-whoosh build targets"
	@echo "  ========================="
	@echo ""
	@echo "  Setup (one-time):"
	@echo "    make setup          install rustfmt + clippy"
	@echo "    make setup-cross    add Windows cross-compile target (WSL)"
	@echo "    make setup-cross-gnu add Windows GNU cross-compile target (WSL)"
	@echo "    make setup-android   add Android targets (phone APK build)"
	@echo ""
	@echo "  Build:"
	@echo "    make check          fast type-check, no binary"
	@echo "    make build          debug build"
	@echo "    make release        optimized release build"
	@echo "    make release-win    cross-compile Windows .exe (from WSL)"
	@echo "    make release-win-gnu cross-compile Windows .exe via GNU toolchain"
	@echo "    make build-android  build native binary for Android (arm64)"
	@echo "    make apk-android    build APK for sideload (needs lib + android entry)"
	@echo "    make install-android install APK to connected device (requires adb)"
	@echo ""
	@echo "  Run:"
	@echo "    make run            run with info logging"
	@echo "    make run-debug      run with verbose logging"
	@echo "    make run-trace      run with trace-level logging"
	@echo "    make run-release    run optimized build"
	@echo ""
	@echo "  Code quality:"
	@echo "    make fmt            format code"
	@echo "    make fmt-check      check formatting (CI-friendly)"
	@echo "    make lint           clippy linter"
	@echo "    make qa             format + lint"
	@echo "    make ci             all checks (fmt-check + lint + check)"
	@echo ""
	@echo "  Info:"
	@echo "    make size           show release binary size"
	@echo "    make loc            count lines of source"
	@echo "    make deps           dependency tree"
	@echo "    make outdated       check for outdated deps"
	@echo "    make clean          remove build artifacts"
	@echo ""
