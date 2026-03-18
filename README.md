# zwift-whoosh

A lightweight Windows CLI that bridges Zwift BLE controllers to MyWhoosh HD
via the MyWhoosh Link protocol. One small binary, no UI, no framework overhead.

## What it does

```
Zwift Click/Play/Ride  --(BLE)-->  zwift-whoosh  --(TCP/JSON)-->  MyWhoosh HD
```

- Scans for and auto-connects to Zwift BLE controllers
- Translates button presses to MyWhoosh Link JSON commands
- Runs a TCP server on port 21587 (same protocol as the official MyWhoosh Link app)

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

## Building

```
cargo build --release
```

Binary lands at `target/release/zwift-whoosh.exe` (~2-3 MB).

## Usage

1. Close the official MyWhoosh Link app if running (they share port 21587)
2. Run `zwift-whoosh.exe`
3. Turn on your Zwift controller(s)
4. Open MyWhoosh HD — it auto-connects to the bridge

For verbose output:

```
set RUST_LOG=debug
zwift-whoosh.exe
```

## Requirements

- Windows 10+ with Bluetooth LE
- Zwift controller(s) **not** connected to Zwift / Companion / any other BLE app
