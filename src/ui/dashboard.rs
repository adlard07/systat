use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Paragraph, Row, Table};

use crate::system::cpu::Cpu;
use crate::system::disk::Disk;
use crate::system::memory::Memory;
use crate::system::network::Network;
use crate::system::processes::Processes;
use crate::utils::{format_gib, format_mib};

const BG: Color = Color::Black;
const LABEL: Color = Color::Magenta;
const VALUE: Color = Color::White;
const BORDER: Color = Color::DarkGray;
const GREEN: Color = Color::Green;
const CYAN: Color = Color::Cyan;

const WIDE_MIN_WIDTH: u16 = 84;
const WIDE_MIN_HEIGHT: u16 = 18;

pub fn draw(
    frame: &mut Frame,
    cpu: &Cpu,
    memory: &Memory,
    disk: &Disk,
    network: &Network,
    processes: &Processes,
) {
    let area = frame.area();
    frame.render_widget(Block::default().style(base()), area);

    if area.width == 0 || area.height == 0 {
        return;
    }

    let show_header = area.height >= 6;
    let [header_area, body_area] = Layout::vertical([
        Constraint::Length(u16::from(show_header)),
        Constraint::Min(1),
    ])
    .areas(area);

    if show_header {
        render_header(frame, header_area, area.width, processes.entries.len());
    }

    if area.width >= WIDE_MIN_WIDTH && area.height >= WIDE_MIN_HEIGHT {
        draw_wide(frame, body_area, cpu, memory, disk, network, processes);
    } else {
        draw_stacked(frame, body_area, cpu, memory, disk, network, processes);
    }
}

fn draw_wide(
    frame: &mut Frame,
    area: Rect,
    cpu: &Cpu,
    memory: &Memory,
    disk: &Disk,
    network: &Network,
    processes: &Processes,
) {
    let left_percentage = if area.width >= 140 {
        55
    } else if area.width >= 110 {
        58
    } else {
        62
    };

    let [left_area, right_area] = Layout::horizontal([
        Constraint::Percentage(left_percentage),
        Constraint::Percentage(100 - left_percentage),
    ])
    .areas(area);

    let [cpu_area, middle_area, network_area] = Layout::vertical([
        Constraint::Percentage(42),
        Constraint::Percentage(33),
        Constraint::Percentage(25),
    ])
    .areas(left_area);

    let [memory_area, disk_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(middle_area);

    render_cpu(frame, cpu_area, cpu);
    render_memory(frame, memory_area, memory);
    render_disks(frame, disk_area, disk);
    render_network(frame, network_area, network);
    render_processes(frame, right_area, processes);
}

fn draw_stacked(
    frame: &mut Frame,
    area: Rect,
    cpu: &Cpu,
    memory: &Memory,
    disk: &Disk,
    network: &Network,
    processes: &Processes,
) {
    let [cpu_area, middle_area, network_area, process_area] = Layout::vertical([
        Constraint::Percentage(40),
        Constraint::Percentage(24),
        Constraint::Percentage(16),
        Constraint::Min(5),
    ])
    .areas(area);

    let [memory_area, disk_area] = if area.width >= 50 {
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(middle_area)
    } else {
        Layout::vertical([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(middle_area)
    };

    render_cpu(frame, cpu_area, cpu);
    render_memory(frame, memory_area, memory);
    render_disks(frame, disk_area, disk);
    render_network(frame, network_area, network);
    render_processes(frame, process_area, processes);
}

fn base() -> Style {
    Style::default().bg(BG)
}

fn value_style() -> Style {
    Style::default().fg(VALUE).bg(BG)
}

fn label_style() -> Style {
    Style::default().fg(LABEL).bg(BG)
}

fn panel(title: impl Into<String>, color: Color) -> Block<'static> {
    let title = title.into();
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(BORDER))
        .title(Line::from(Span::styled(
            format!(" {title} "),
            Style::default()
                .fg(color)
                .bg(BG)
                .add_modifier(Modifier::BOLD),
        )))
        .style(base())
}

fn render_header(frame: &mut Frame, area: Rect, width: u16, process_count: usize) {
    let mut spans = vec![Span::styled(
        " SYSTATE ",
        Style::default()
            .fg(BG)
            .bg(GREEN)
            .add_modifier(Modifier::BOLD),
    )];

    if width >= 60 {
        spans.push(Span::styled(
            "  cpu  mem  disks  net  proc  ",
            Style::default().fg(Color::Gray).bg(BG),
        ));
    }
    if width >= 36 {
        spans.push(Span::styled(
            format!("│ {process_count} processes "),
            Style::default().fg(CYAN).bg(BG),
        ));
    }
    if width >= 26 {
        spans.push(Span::styled(
            "│ x / Ctrl+C quit",
            Style::default().fg(Color::DarkGray).bg(BG),
        ));
    }

    frame.render_widget(Paragraph::new(Line::from(spans)).style(base()), area);
}

fn percent(used: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        used as f64 / total as f64 * 100.0
    }
}

fn bar_spans(percent: f64, width: usize, color: Color) -> Vec<Span<'static>> {
    let width = width.max(1);
    let filled = ((percent.clamp(0.0, 100.0) / 100.0) * width as f64).round() as usize;
    let filled = filled.min(width);

    vec![
        Span::styled("█".repeat(filled), Style::default().fg(color).bg(BG)),
        Span::styled(
            "░".repeat(width - filled),
            Style::default().fg(Color::DarkGray).bg(BG),
        ),
    ]
}

fn core_spans(label: &str, usage: f32, bar_width: usize) -> Vec<Span<'static>> {
    let mut spans = vec![Span::styled(format!("{label:<3}"), label_style())];
    spans.extend(bar_spans(f64::from(usage), bar_width, GREEN));
    spans.push(Span::styled(format!(" {usage:>5.1}%"), value_style()));
    spans
}

fn render_cpu(frame: &mut Frame, area: Rect, cpu: &Cpu) {
    let content_width = area.width.saturating_sub(2) as usize;
    let content_height = area.height.saturating_sub(2) as usize;
    let columns = (content_width / 28).clamp(1, 4);
    let column_width = content_width / columns;
    let core_bar_width = column_width.saturating_sub(12).clamp(4, 18);

    let mut lines = Vec::new();
    if content_height >= 3 {
        lines.push(Line::from(vec![
            Span::styled("Model  ", label_style()),
            Span::styled(cpu.brand.clone(), value_style()),
        ]));
    }

    let overall_bar = content_width.saturating_sub(18).clamp(8, 32);
    let mut overall_spans = vec![Span::styled("CPU    ", label_style())];
    overall_spans.extend(bar_spans(f64::from(cpu.overall_usage), overall_bar, GREEN));
    overall_spans.push(Span::styled(
        format!(
            " {:>5.1}%  {:.2} GHz",
            cpu.overall_usage,
            cpu.frequency_mhz as f64 / 1000.0
        ),
        value_style(),
    ));
    lines.push(Line::from(overall_spans));

    let reserved = lines.len() + usize::from(content_height >= 5);
    let max_core_rows = content_height.saturating_sub(reserved);
    let cores_to_show = cpu
        .per_core_usage
        .len()
        .min(max_core_rows.saturating_mul(columns));

    for row in 0..cores_to_show.div_ceil(columns) {
        let mut spans = Vec::new();
        for column in 0..columns {
            let index = row * columns + column;
            if index >= cores_to_show {
                break;
            }
            if column > 0 {
                spans.push(Span::raw(" "));
            }
            spans.extend(core_spans(
                &format!("C{index}"),
                cpu.per_core_usage[index],
                core_bar_width,
            ));
        }
        lines.push(Line::from(spans));
    }

    if content_height >= 5 {
        lines.push(Line::from(vec![
            Span::styled("Load   ", label_style()),
            Span::styled(
                format!(
                    "{:.2}  {:.2}  {:.2}",
                    cpu.load_average.0, cpu.load_average.1, cpu.load_average.2
                ),
                value_style(),
            ),
        ]));
    }

    let paragraph = Paragraph::new(lines)
        .block(panel("cpu", GREEN))
        .style(base());
    frame.render_widget(paragraph, area);
}

fn render_memory(frame: &mut Frame, area: Rect, memory: &Memory) {
    let content_width = area.width.saturating_sub(2) as usize;
    let content_height = area.height.saturating_sub(2) as usize;
    let bar_width = content_width.saturating_sub(4).clamp(4, 32);
    let ram_percent = percent(memory.used_memory, memory.total_memory);
    let swap_percent = percent(memory.used_swap, memory.total_swap);

    let ram_line = Line::from(vec![
        Span::styled("RAM    ", label_style()),
        Span::styled(
            format!(
                "{} / {}  {:.1}%",
                format_gib(memory.used_memory),
                format_gib(memory.total_memory),
                ram_percent
            ),
            value_style(),
        ),
    ]);
    let swap_line = Line::from(vec![
        Span::styled("Swap   ", label_style()),
        Span::styled(
            format!(
                "{} / {}  {:.1}%",
                format_gib(memory.used_swap),
                format_gib(memory.total_swap),
                swap_percent
            ),
            value_style(),
        ),
    ]);

    let mut lines = if content_height >= 4 {
        vec![
            ram_line,
            Line::from(bar_spans(ram_percent, bar_width, CYAN)),
            swap_line,
            Line::from(bar_spans(swap_percent, bar_width, Color::Magenta)),
        ]
    } else {
        vec![ram_line, swap_line]
    };

    let remaining = content_height.saturating_sub(lines.len());
    for process in memory.processes.iter().take(remaining.min(2)) {
        lines.push(Line::from(vec![
            Span::styled("Top    ", label_style()),
            Span::styled(
                format!("{} ({:.1}%)", process.name, process.percent_of_total),
                value_style(),
            ),
        ]));
    }

    let paragraph = Paragraph::new(lines)
        .block(panel("mem", CYAN))
        .style(base());
    frame.render_widget(paragraph, area);
}

fn render_disks(frame: &mut Frame, area: Rect, disk: &Disk) {
    let content_width = area.width.saturating_sub(2) as usize;
    let content_height = area.height.saturating_sub(2) as usize;
    let bar_width = content_width.saturating_sub(22).clamp(4, 16);

    let mut lines = Vec::new();
    for entry in disk.entries.iter().take(content_height) {
        let usage = percent(entry.used, entry.total);
        let mut spans = vec![Span::styled(
            format!("{:<8}", entry.mount_point),
            label_style(),
        )];
        spans.extend(bar_spans(usage, bar_width, Color::Magenta));
        spans.push(Span::styled(
            format!(
                " {:>4.0}% {:.1}/{:.1}G",
                usage,
                entry.used as f64 / 1024.0_f64.powi(3),
                entry.total as f64 / 1024.0_f64.powi(3)
            ),
            value_style(),
        ));
        lines.push(Line::from(spans));
    }

    let paragraph = Paragraph::new(lines)
        .block(panel("disks", Color::Magenta))
        .style(base());
    frame.render_widget(paragraph, area);
}

fn render_network(frame: &mut Frame, area: Rect, network: &Network) {
    let content_height = area.height.saturating_sub(2) as usize;
    let mut lines = Vec::new();

    if content_height > 0 {
        lines.push(Line::from(vec![
            Span::styled("Total  ", label_style()),
            Span::styled(
                format!(
                    "rx {} / tx {}",
                    format_mib(network.total_received),
                    format_mib(network.total_transmitted)
                ),
                value_style(),
            ),
        ]));
    }

    let visible_interfaces = content_height.saturating_sub(1);
    for entry in network.interfaces.iter().take(visible_interfaces) {
        lines.push(Line::from(vec![
            Span::styled(format!("{:<8}", entry.interface), label_style()),
            Span::styled(
                format!(
                    "rx {:>6.2}%  tx {:>6.2}%",
                    entry.received_percent, entry.transmitted_percent
                ),
                value_style(),
            ),
        ]));
    }

    let paragraph = Paragraph::new(lines)
        .block(panel("net", GREEN))
        .style(base());
    frame.render_widget(paragraph, area);
}

fn render_processes(frame: &mut Frame, area: Rect, processes: &Processes) {
    let show_pid = area.width >= 50;
    let show_cpu = area.width >= 28;
    let show_mem = area.width >= 42;

    let header_style = Style::default()
        .fg(CYAN)
        .bg(BG)
        .add_modifier(Modifier::BOLD);

    let mut header_cells = Vec::new();
    let mut widths = Vec::new();

    if show_pid {
        header_cells.push(Cell::from("PID").style(header_style));
        widths.push(Constraint::Length(7));
    }
    header_cells.push(Cell::from("PROGRAM").style(header_style));
    widths.push(Constraint::Min(10));
    if show_cpu {
        header_cells.push(Cell::from("CPU%").style(header_style));
        widths.push(Constraint::Length(6));
    }
    if show_mem {
        header_cells.push(Cell::from("MEM").style(header_style));
        widths.push(Constraint::Length(10));
    }

    let visible_rows = area.height.saturating_sub(4) as usize;
    let rows: Vec<Row> = processes
        .entries
        .iter()
        .take(visible_rows)
        .map(|process| {
            let mut cells = Vec::new();
            if show_pid {
                cells.push(Cell::from(process.pid.to_string()).style(value_style()));
            }
            cells.push(Cell::from(process.name.clone()).style(value_style()));
            if show_cpu {
                cells.push(Cell::from(format!("{:>5.1}", process.cpu_usage)).style(value_style()));
            }
            if show_mem {
                cells.push(Cell::from(format_gib(process.memory)).style(value_style()));
            }
            Row::new(cells).style(base())
        })
        .collect();

    let table = Table::new(rows, widths)
        .header(Row::new(header_cells).style(base()).bottom_margin(1))
        .column_spacing(1)
        .style(base())
        .block(panel(
            format!("proc · {} processes", processes.entries.len()),
            CYAN,
        ));

    frame.render_widget(table, area);
}
