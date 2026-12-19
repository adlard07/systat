mod config;
mod logger;
mod system;
mod ui;
mod utils;

use std::io;
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::style::{Color, ResetColor, SetBackgroundColor};
use ratatui::DefaultTerminal;
use sysinfo::{CpuRefreshKind, Disks, MemoryRefreshKind, Networks, RefreshKind, System};

use config::Config;
use logger::Logger;
use system::cpu::Cpu;
use system::disk::Disk;
use system::memory::Memory;
use system::network::Network;
use system::processes::Processes;
use utils::format_log_entry;

const REFRESH_INTERVAL: Duration = Duration::from_millis(250);
const CONFIG_PATH: &str = "Cargo.toml";
const LOG_PATH: &str = "SYSTATE.log";

struct TerminalSession;

impl TerminalSession {
    fn init() -> io::Result<(DefaultTerminal, Self)> {
        let terminal = ratatui::try_init()?;

        if let Err(error) = execute!(io::stdout(), SetBackgroundColor(Color::Black)) {
            let _ = ratatui::try_restore();
            return Err(error);
        }

        Ok((terminal, Self))
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), ResetColor);
        let _ = ratatui::try_restore();
    }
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

    let (mut terminal, _session) = TerminalSession::init()?;
    let mut logger = if config.write_logs {
        Some(Logger::open(LOG_PATH)?)
    } else {
        None
    };

    loop {
        let cpu = Cpu::collect(&mut system);
        let processes = Processes::collect(&mut system);
        let memory = Memory::collect(&mut system, &processes);
        let disk = Disk::collect(&mut disks);
        let network = Network::collect(&mut networks);

        if let Some(logger) = logger.as_mut() {
            logger.log(&format_log_entry(
                &cpu, &memory, &disk, &network, &processes,
            ))?;
        }

        terminal.draw(|frame| {
            ui::dashboard::draw(frame, &cpu, &memory, &disk, &network, &processes);
        })?;

        if wait_for_stop_or_timeout()? {
            break;
        }
    }

    Ok(())
}
