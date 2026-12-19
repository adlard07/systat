use sysinfo::System;

#[derive(Debug)]
pub struct Memory {
    pub total_memory: u64,
    pub used_memory: u64,
    pub total_swap: u64,
    pub used_swap: u64,
}

impl Memory {
    pub fn collect(system: &mut System) -> Self {
        system.refresh_memory();

        Self {
            total_memory: system.total_memory(),
            used_memory: system.used_memory(),
            total_swap: system.total_swap(),
            used_swap: system.used_swap(),
        }
    }
}
