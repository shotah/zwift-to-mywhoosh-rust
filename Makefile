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
# Native Linux build (only useful for TCP server testing, BLE won't work):
#   make release
#
# MyWhoosh Link protocol:
#   TCP server on port 21587. MyWhoosh HD connects as a client.
#   JSON messages like: {"MessageType":"Controls","InGameControls":{"GearShifting":"1"}}

.PHONY: check build release run run-debug run-release fmt lint clean size \
        setup setup-cross release-win help

# ---------- toolchain setup ----------

# One-time: install formatter + linter
setup:
	rustup component add rustfmt clippy

# One-time: add the Windows MSVC cross-compile target (for WSL -> .exe)
setup-cross:
	rustup target add x86_64-pc-windows-msvc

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
	@echo ""
	@echo "  Build:"
	@echo "    make check          fast type-check, no binary"
	@echo "    make build          debug build"
	@echo "    make release        optimized release build"
	@echo "    make release-win    cross-compile Windows .exe (from WSL)"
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
