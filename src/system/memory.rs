use sysinfo::System;

use crate::system::processes::Processes;

#[derive(Debug)]
pub struct ProcessMemory {
    pub pid: u32,
    pub name: String,
    pub memory: u64,
    pub percent_of_total: f64,
}

#[derive(Debug)]
pub struct Memory {
    pub total_memory: u64,
    pub used_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,
    pub processes: Vec<ProcessMemory>,
}

impl Memory {
    pub fn collect(system: &mut System, processes: &Processes) -> Self {
        system.refresh_memory();
        let total_memory = system.total_memory();

        let mut process_memory: Vec<ProcessMemory> = processes
            .entries
            .iter()
            .map(|process| ProcessMemory {
                pid: process.pid,
                name: process.name.clone(),
                memory: process.memory,
                percent_of_total: percent_of_total(process.memory, total_memory),
            })
            .filter(|process| process.memory > 0)
            .collect();
        process_memory.sort_by(|a, b| b.memory.cmp(&a.memory).then_with(|| a.pid.cmp(&b.pid)));

        Self {
            total_memory,
            used_memory: system.used_memory(),
            total_swap: system.total_swap(),
            used_swap: system.used_swap(),
            processes: process_memory,
        }
    }
}

fn percent_of_total(amount: u64, total: u64) -> f64 {
    if total == 0 {
        0.0
    } else {
        amount as f64 / total as f64 * 100.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_percentage_of_total_memory() {
        assert_eq!(percent_of_total(512, 1024), 50.0);
        assert_eq!(percent_of_total(512, 0), 0.0);
    }
}
