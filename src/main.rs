mod config;
mod logger;
mod system;
mod utils;

use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::cursor::MoveTo;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{Clear, ClearType, disable_raw_mode, enable_raw_mode};
use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, Networks, RefreshKind, System};

use config::Config;
use logger::Logger;
use system::cpu::Cpu;
use system::disk::Disk;
use system::memory::Memory;
use system::network::Network;
use utils::{format_gib, format_log_entry, format_mib};

const REFRESH_INTERVAL: Duration = Duration::from_millis(250);
const CONFIG_PATH: &str = "Cargo.toml";
const LOG_PATH: &str = "rustmon.log";

struct RawModeGuard;

impl RawModeGuard {
    fn enable() -> io::Result<Self> {
        enable_raw_mode()?;
        Ok(Self)
    }
}

impl Drop for RawModeGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
    }
}

fn render(cpu: &Cpu, memory: &Memory, disk: &Disk, network: &Network) -> String {
    let mut output = String::new();

    let _ = writeln!(output, "CPU");
    let _ = writeln!(output, "  Overall: {:.1}%", cpu.overall_usage);
    for (core, usage) in cpu.per_core_usage.iter().enumerate() {
        let _ = writeln!(output, "  Core {core}: {usage:.1}%");
    }

    let _ = writeln!(output, "\nRAM");
    let _ = writeln!(
        output,
        "  Memory: {} / {}",
        format_gib(memory.used_memory),
        format_gib(memory.total_memory)
    );
    let _ = writeln!(
        output,
        "  Swap: {} / {}",
        format_gib(memory.used_swap),
        format_gib(memory.total_swap)
    );

    let _ = writeln!(output, "\nDisk");
    for disk in &disk.entries {
        let _ = writeln!(
            output,
            "  {} ({}): {} / {}",
            disk.name,
            disk.mount_point,
            format_gib(disk.used),
            format_gib(disk.total)
        );
    }

    let _ = writeln!(output, "\nNetwork");
    for network in &network.interfaces {
        let _ = writeln!(
            output,
            "  {}: rx {} / tx {}",
            network.interface,
            format_mib(network.total_received),
            format_mib(network.total_transmitted)
        );
    }

    let _ = writeln!(output, "\nPress x or Ctrl+C to exit");
    output.replace('\n', "\r\n")
}

fn is_stop_key(key: &KeyEvent) -> bool {
    match key.code {
        KeyCode::Char('x' | 'X') => true,
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => true,
        _ => false,
    }
}

fn wait_for_stop_or_timeout() -> io::Result<bool> {
    let deadline = Instant::now() + REFRESH_INTERVAL;

    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if event::poll(remaining)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
            && is_stop_key(&key)
        {
            return Ok(true);
        }
    }

    Ok(false)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = Config::load(CONFIG_PATH)?;

    let mut system = System::new_with_specifics(
        RefreshKind::nothing()
            .with_cpu(CpuRefreshKind::nothing().with_usage())
            .with_memory(MemoryRefreshKind::everything()),
    )?;
    let mut disks = Disks::new_with_refreshed_list()?;
    let mut networks = Networks::new_with_refreshed_list()?;

    // CPU usage is measured over an interval.
    thread::sleep(Duration::from_millis(200));

    let _raw_mode = RawModeGuard::enable()?;
    let mut stdout = io::stdout();
    let mut logger = if config.write_logs {
        Some(Logger::open(LOG_PATH)?)
    } else {
        None
    };

    loop {
        let cpu = Cpu::collect(&mut system);
        let memory = Memory::collect(&mut system);
        let disk = Disk::collect(&mut disks);
        let network = Network::collect(&mut networks);

        if let Some(logger) = logger.as_mut() {
            logger.log(&format_log_entry(&cpu, &memory, &disk, &network))?;
        }

        execute!(stdout, Clear(ClearType::All), MoveTo(0, 0))?;
        write!(stdout, "{}", render(&cpu, &memory, &disk, &network))?;
        stdout.flush()?;

        if wait_for_stop_or_timeout()? {
            break;
        }
    }

    Ok(())
}
