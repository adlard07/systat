use sysinfo::System;

#[derive(Debug)]
pub struct Cpu {
    pub overall_usage: f32,
    pub per_core_usage: Vec<f32>,
}

impl Cpu {
    pub fn collect(system: &mut System) -> Self {
        system.refresh_cpu_usage();

        Self {
            overall_usage: system.global_cpu_usage(),
            per_core_usage: system.cpus().iter().map(|cpu| cpu.usage()).collect(),
        }
    }
}
