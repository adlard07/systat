# SYSTATE

A lightweight Linux system monitor written in Rust. `systat-rust` collects live CPU, memory, disk, and network statistics from `sysinfo` and displays them in a refreshing terminal dashboard.

## Surface-Level Overview

SYSTATE:

- Shows overall and per-core CPU usage.
- Shows RAM and swap usage.
- Lists mounted disks with used and total capacity.
- Lists network interfaces with received and transmitted totals.
- Lists running processes with CPU and memory usage.
- Refreshes every 250 ms in an interactive terminal loop.
- Exits when `x` or `Ctrl+C` is pressed.
- Optionally writes snapshots to `SYSTATE.log`.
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
| `src/system/processes.rs` | `Processes` snapshot containing all running processes |
| `src/ui/dashboard.rs` | Ratatui dashboard layout and widgets |
| `src/config.rs` | Loads `write_logs` from `[package.metadata.SYSTATE]` in `Cargo.toml` |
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

When `write_logs = true`, each refresh appends one timestamped line to `SYSTATE.log`. Before or after appending, the logger prunes entries so that the file stays within **1 MiB** and contains no entries older than **7 days**, whichever limit is reached first. Rewrites use a temporary file followed by a rename.

### Terminal Handling

The dashboard is rendered with `ratatui` over a `crossterm` backend. The layout adapts to the terminal size: wide terminals use a split CPU/process layout, narrower terminals stack the panels, and individual panels progressively hide secondary fields as space shrinks. The terminal uses raw mode, the alternate screen, and a black background. `x`, `X`, and `Ctrl+C` stop the program. A `TerminalSession` guard restores the terminal state on exit.

## Methodology

- Keep collection logic independent from rendering and application control.
- Use one small module with an explicit struct and `collect` method per metric domain.
- Depend only on mature crates needed for the current scope (`sysinfo`, `crossterm`, and `ratatui`).
- Parse configuration with a small dependency-free parser and safe defaults.
- Avoid shared mutable state; pass the required `sysinfo` handles into each collector.
- Handle terminal restoration deterministically with RAII.
- Enforce log retention by both size and age with unit tests for pruning behavior.
- Verify changes with `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.

## What It Has Achieved

SYSTATE currently provides a working, modular live system monitor with:

- Five independent, extensible metric modules.
- A btop-inspired, responsive ratatui dashboard with CPU, memory, disk, network, and process panels.
- Interactive, continuously refreshing terminal output.
- Clean shutdown and terminal restoration.
- Configurable, size- and age-bounded log retention.
- Formatting separated from collection and control flow.
- Seven passing unit tests covering configuration parsing, percentage calculations, and log pruning.

Not yet implemented: process management actions, GPU metrics, and historical graphs.
