use sysinfo::Networks;

#[derive(Debug)]
pub struct NetworkEntry {
    pub interface: String,
    pub total_received: u64,
    pub total_transmitted: u64,
}

#[derive(Debug)]
pub struct Network {
    pub interfaces: Vec<NetworkEntry>,
}

impl Network {
    pub fn collect(networks: &mut Networks) -> Self {
        networks.refresh(true);

        let mut interfaces: Vec<NetworkEntry> = networks
            .iter()
            .map(|(interface, data)| NetworkEntry {
                interface: interface.to_string_lossy().into_owned(),
                total_received: data.total_received(),
                total_transmitted: data.total_transmitted(),
            })
            .collect();
        interfaces.sort_by(|a, b| a.interface.cmp(&b.interface));

        Self { interfaces }
    }
}
