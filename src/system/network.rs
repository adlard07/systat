use sysinfo::Networks;

#[derive(Debug)]
pub struct NetworkEntry {
    pub interface: String,
    pub total_received: u64,
    pub total_transmitted: u64,
    pub received_percent: f64,
    pub transmitted_percent: f64,
}

#[derive(Debug)]
pub struct Network {
    pub total_received: u64,
    pub total_transmitted: u64,
    pub interfaces: Vec<NetworkEntry>,
}

impl Network {
    pub fn collect(networks: &mut Networks) -> Self {
        networks.refresh(true);

        let total_received = networks
            .values()
            .fold(0u64, |sum, data| sum.saturating_add(data.total_received()));
        let total_transmitted = networks.values().fold(0u64, |sum, data| {
            sum.saturating_add(data.total_transmitted())
        });

        let mut interfaces: Vec<NetworkEntry> = networks
            .iter()
            .map(|(interface, data)| {
                let received = data.total_received();
                let transmitted = data.total_transmitted();

                NetworkEntry {
                    interface: interface.to_string_lossy().into_owned(),
                    total_received: received,
                    total_transmitted: transmitted,
                    received_percent: percent_of_total(received, total_received),
                    transmitted_percent: percent_of_total(transmitted, total_transmitted),
                }
            })
            .collect();
        interfaces.sort_by(|a, b| {
            b.total_received
                .saturating_add(b.total_transmitted)
                .cmp(&a.total_received.saturating_add(a.total_transmitted))
                .then_with(|| a.interface.cmp(&b.interface))
        });

        Self {
            total_received,
            total_transmitted,
            interfaces,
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
    fn calculates_percentage_of_total_traffic() {
        assert_eq!(percent_of_total(512, 1024), 50.0);
        assert_eq!(percent_of_total(512, 0), 0.0);
    }
}
