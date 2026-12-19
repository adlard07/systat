use crate::system::cpu::Cpu;
use crate::system::disk::Disk;
use crate::system::memory::Memory;
use crate::system::network::Network;

pub fn format_gib(bytes: u64) -> String {
    format!("{:.2} GiB", bytes as f64 / 1024.0_f64.powi(3))
}

pub fn format_mib(bytes: u64) -> String {
    format!("{:.2} MiB", bytes as f64 / 1024.0_f64.powi(2))
}

pub fn format_log_entry(cpu: &Cpu, memory: &Memory, disk: &Disk, network: &Network) -> String {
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
                "{}:{}/{}",
                network.interface,
                format_mib(network.total_received),
                format_mib(network.total_transmitted)
            )
        })
        .collect::<Vec<_>>()
        .join(";");

    format!(
        "cpu={:.1}% cores=[{}] mem={}/{} swap={}/{} disks=[{}] net=[{}]",
        cpu.overall_usage,
        cores,
        format_gib(memory.used_memory),
        format_gib(memory.total_memory),
        format_gib(memory.used_swap),
        format_gib(memory.total_swap),
        disks,
        networks
    )
}
