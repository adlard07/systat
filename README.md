# SYSTATE

A lightweight Linux system monitor written in Rust. `systat-rust` collects live CPU, memory, disk, network, and process statistics with `sysinfo` and renders them in a responsive terminal dashboard built on `ratatui`.

## Features

- Overall and per-core CPU usage, CPU model, frequency, and load average.
- RAM and swap usage with the top memory-consuming processes.
- Mounted disks with used and total capacity.
- Network interfaces with received and transmitted totals and traffic shares.
- Process table with PID, program name, CPU usage, and memory usage.
- Adaptive layout that rearranges panels and hides secondary fields as the terminal shrinks.
- Black dashboard background, independent of the terminal color scheme.
- Continuous refresh every 250 ms.
- Clean exit with `x`, `X`, or `Ctrl+C`.
- Optional size- and age-bounded logging to `SYSTATE.log`.
- Configuration read from `Cargo.toml`.

## Requirements

- Linux.
- Rust 1.85 or newer (the crate uses the 2024 edition).
- A terminal that supports ANSI colors and the alternate screen.

## Usage

Run the dashboard:

```sh
cargo run --release
```

Stop it with `x`, `X`, or `Ctrl+C`.

### Prebuilt Executable

A prebuilt x86-64 Linux executable is included at `bin/systate-rust`:

```sh
./bin/systate-rust
```

The binary is dynamically linked against glibc. Run it from the project root to use the repository's `Cargo.toml`, or provide a `Cargo.toml` in the working directory for configuration. To build for another architecture or platform, use `cargo build --release`.

## Configuration

Configuration lives in `Cargo.toml` under `[package.metadata.SYSTATE]`:

```toml
[package.metadata.SYSTATE]
write_logs = false
```

- `write_logs` defaults to `false`.
- Set it to `true` to append one snapshot per refresh to `SYSTATE.log` in the working directory.
- Invalid values or unknown keys in the section are rejected at startup.

## Architecture

| Path | Responsibility |
| --- | --- |
| `src/main.rs` | Application setup, collection loop, input handling, and terminal coordination |
| `src/system/` | Independent metric collectors, one module per domain |
| `src/system/cpu.rs` | `Cpu` snapshot with model, frequency, load average, and overall/per-core usage |
| `src/system/memory.rs` | `Memory` snapshot with RAM, swap, and per-process memory shares |
| `src/system/disk.rs` | `Disk` snapshot containing sorted disk entries |
| `src/system/network.rs` | `Network` snapshot containing sorted interface entries and traffic shares |
| `src/system/processes.rs` | `Processes` snapshot containing all running processes, sorted by name |
| `src/ui/dashboard.rs` | Responsive ratatui layout and widgets |
| `src/config.rs` | Loads `write_logs` from `[package.metadata.SYSTATE]` in `Cargo.toml` |
| `src/logger.rs` | Appends timestamped snapshots and enforces retention limits |
| `src/utils.rs` | Shared byte-unit and log-line formatting |

## Data Flow

1. `main` loads configuration from `Cargo.toml`.
2. `sysinfo::System`, `Disks`, and `Networks` are initialized with the required refresh kinds.
3. CPU usage is sampled over a short 200 ms interval before the first frame.
4. Each loop iteration collects, in order, CPU, processes, memory, disks, and network.
5. The memory collector reuses the process snapshot to calculate per-process memory shares.
6. The snapshots are optionally written through `Logger`.
7. The dashboard is rendered with `ratatui`.
8. Input is polled for up to 250 ms before the next refresh.

## Rendering

The dashboard uses the alternate screen, raw mode, and an explicit black background. On wide terminals (at least 84 columns by 18 rows), CPU, memory, disks, and network sit on the left with the process table on the right. Narrower terminals stack the panels vertically.

Panels adapt independently:

- CPU cores are arranged in one to four columns, limited by the available width and height.
- The header progressively drops the section list, process count, and quit hint.
- The process table hides PID, CPU%, and MEM columns as width decreases.
- Lists and bars are clamped or truncated to the space available.

A `TerminalSession` guard resets colors and restores the terminal on exit, including error paths.

## Logging and Retention

When `write_logs = true`, each refresh appends one timestamped line to `SYSTATE.log`. A line includes CPU usage, per-core usage, memory and swap totals, top memory consumers, process count, top processes, disks, and network interfaces.

The logger prunes entries at startup and whenever either limit is exceeded:

- Maximum file size: **1 MiB**.
- Maximum entry age: **7 days**.

Rewrites use a temporary file followed by a rename.

## Methodology

- Keep collection logic independent from rendering and application control.
- Use one small module with an explicit struct and `collect` method per metric domain.
- Depend only on mature crates needed for the current scope (`sysinfo`, `crossterm`, and `ratatui`).
- Parse configuration with a small dependency-free parser and safe defaults.
- Avoid shared mutable state; pass the required `sysinfo` handles into each collector.
- Handle terminal restoration deterministically with RAII.
- Enforce log retention by both size and age with unit tests for pruning behavior.
- Verify changes with `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`.

## Tests

```sh
cargo test
```

Seven unit tests cover configuration defaults and parsing, percentage calculations for memory and network shares, and both log-retention limits.

## Current Scope

SYSTATE currently provides a working, modular live system monitor with:

- Five independent, extensible metric modules.
- A btop-inspired, responsive ratatui dashboard.
- Interactive, continuously refreshing terminal output.
- Clean shutdown and terminal restoration.
- Configurable, size- and age-bounded log retention.
- Formatting separated from collection and control flow.

Not yet implemented: process management actions, GPU metrics, historical graphs, and sortable or filterable process views.
