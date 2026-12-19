# RustMon

A lightweight Linux system monitor written in Rust. `systat-rust` collects live CPU, memory, disk, and network statistics from `sysinfo` and displays them in a refreshing terminal dashboard.

## Surface-Level Overview

RustMon:

- Shows overall and per-core CPU usage.
- Shows RAM and swap usage.
- Lists mounted disks with used and total capacity.
- Lists network interfaces with received and transmitted totals.
- Refreshes every 250 ms in an interactive terminal loop.
- Exits when `x` or `Ctrl+C` is pressed.
- Optionally writes snapshots to `rustmon.log`.
- Reads its configuration from `Cargo.toml`.

Run it with:

```sh
cargo run
```

## Technical Deep Dive

### Architecture

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | Application setup, collection loop, input handling, and terminal coordination |
| `src/system/` | Independent metric collectors, one module per domain |
| `src/system/cpu.rs` | `Cpu` snapshot containing overall and per-core usage |
| `src/system/memory.rs` | `Memory` snapshot for RAM and swap |
| `src/system/disk.rs` | `Disk` snapshot containing sorted disk entries |
| `src/system/network.rs` | `Network` snapshot containing sorted interface entries |
| `src/config.rs` | Loads `write_logs` from `[package.metadata.rustmon]` in `Cargo.toml` |
| `src/logger.rs` | Appends timestamped snapshots and enforces retention limits |
| `src/utils.rs` | Shared byte-unit and log-line formatting |

### Data Flow

1. `main` loads configuration from `Cargo.toml`.
2. `sysinfo::System`, `Disks`, and `Networks` are initialized.
3. After an initial 200 ms sampling delay, each loop iteration calls `collect` on all four stat modules.
4. The resulting snapshots are optionally logged through `Logger`.
5. The dashboard is rendered and flushed to stdout.
6. Input is polled for up to 250 ms while waiting for the next refresh.

### Logging and Retention

When `write_logs = true`, each refresh appends one timestamped line to `rustmon.log`. Before or after appending, the logger prunes entries so that the file stays within **1 MiB** and contains no entries older than **7 days**, whichever limit is reached first. Rewrites use a temporary file followed by a rename.

### Terminal Handling

`crossterm` enables raw mode for non-blocking key detection. `x`, `X`, and `Ctrl+C` stop the program. A `RawModeGuard` restores the terminal on exit. Each frame clears the terminal and moves the cursor home before redrawing.

## Methodology

- Keep collection logic independent from rendering and application control.
- Use one small module with an explicit struct and `collect` method per metric domain.
- Depend only on mature crates needed for the current scope (`sysinfo` and `crossterm`).
- Parse configuration with a small dependency-free parser and safe defaults.
- Avoid shared mutable state; pass the required `sysinfo` handles into each collector.
- Handle terminal restoration deterministically with RAII.
- Enforce log retention by both size and age with unit tests for pruning behavior.
- Verify changes with `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.

## What It Has Achieved

RustMon currently provides a working, modular live system monitor with:

- Four independent, extensible metric modules.
- Interactive, continuously refreshing terminal output.
- Clean shutdown and terminal restoration.
- Configurable, size- and age-bounded log retention.
- Formatting separated from collection and control flow.
- Five passing unit tests covering configuration parsing and log pruning.

Not yet implemented: process monitoring and management, GPU metrics, historical graphs, and a full `ratatui`-based interface.
