use sysinfo::System;

#[derive(Debug)]
pub struct Cpu {
    pub brand: String,
    pub frequency_mhz: u64,
    pub load_average: (f64, f64, f64),
    pub overall_usage: f32,
    pub per_core_usage: Vec<f32>,
}

impl Cpu {
    pub fn collect(system: &mut System) -> Self {
        system.refresh_cpu_usage();

        let first_cpu = system.cpus().first();
        let load = System::load_average().unwrap_or(sysinfo::LoadAvg {
            one: 0.0,
            five: 0.0,
            fifteen: 0.0,
        });

        Self {
            brand: first_cpu
                .map(|cpu| cpu.brand().to_owned())
                .unwrap_or_else(|| "Unknown CPU".to_owned()),
            frequency_mhz: first_cpu.map(|cpu| cpu.frequency()).unwrap_or(0),
            load_average: (load.one, load.five, load.fifteen),
            overall_usage: system.global_cpu_usage(),
            per_core_usage: system.cpus().iter().map(|cpu| cpu.usage()).collect(),
        }
    }
}
