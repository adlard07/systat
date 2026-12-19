use crate::system::cpu::Cpu;
use crate::system::disk::Disk;
use crate::system::memory::Memory;
use crate::system::network::Network;
use crate::system::processes::Processes;

pub fn format_gib(bytes: u64) -> String {
    format!("{:.2} GiB", bytes as f64 / 1024.0_f64.powi(3))
}

pub fn format_mib(bytes: u64) -> String {
    format!("{:.2} MiB", bytes as f64 / 1024.0_f64.powi(2))
}

pub fn format_log_entry(
    cpu: &Cpu,
    memory: &Memory,
    disk: &Disk,
    network: &Network,
    processes: &Processes,
) -> String {
    let cores = cpu
        .per_core_usage
        .iter()
        .map(|usage| format!("{usage:.1}"))
        .collect::<Vec<_>>()
        .join(",");

    let disks = disk
        .entries
        .iter()
        .map(|disk| {
            format!(
                "{}@{}:{}/{}",
                disk.name,
                disk.mount_point,
                format_gib(disk.used),
                format_gib(disk.total)
            )
        })
        .collect::<Vec<_>>()
        .join(";");

    let networks = network
        .interfaces
        .iter()
        .map(|network| {
            format!(
                "{}:{}({:.2}%)/{}({:.2}%)",
                network.interface,
                format_mib(network.total_received),
                network.received_percent,
                format_mib(network.total_transmitted),
                network.transmitted_percent
            )
        })
        .collect::<Vec<_>>()
        .join(";");

    let memory_processes = memory
        .processes
        .iter()
        .take(5)
        .map(|process| {
            format!(
                "{}[{}]:{:.2}%",
                process.name, process.pid, process.percent_of_total
            )
        })
        .collect::<Vec<_>>()
        .join(";");

    let top_processes = processes
        .entries
        .iter()
        .take(5)
        .map(|process| {
            format!(
                "{}[{}]:{:.1}%:{}",
                process.name,
                process.pid,
                process.cpu_usage,
                format_gib(process.memory)
            )
        })
        .collect::<Vec<_>>()
        .join(";");

    format!(
        "cpu={:.1}% cores=[{}] mem={}/{} swap={}/{} mem_procs=[{}] procs={} top_procs=[{}] disks=[{}] net=[{}]",
        cpu.overall_usage,
        cores,
        format_gib(memory.used_memory),
        format_gib(memory.total_memory),
        format_gib(memory.used_swap),
        format_gib(memory.total_swap),
        memory_processes,
        processes.entries.len(),
        top_processes,
        disks,
        networks
    )
}
