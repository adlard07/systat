use sysinfo::Disks;

#[derive(Debug)]
pub struct DiskEntry {
    pub name: String,
    pub mount_point: String,
    pub used: u64,
    pub total: u64,
}

#[derive(Debug)]
pub struct Disk {
    pub entries: Vec<DiskEntry>,
}

impl Disk {
    pub fn collect(disks: &mut Disks) -> Self {
        disks.refresh(true);

        let mut entries: Vec<DiskEntry> = disks
            .iter()
            .map(|disk| {
                let total = disk.total_space();
                DiskEntry {
                    name: disk.name().to_string_lossy().into_owned(),
                    mount_point: disk.mount_point().display().to_string(),
                    used: total.saturating_sub(disk.available_space()),
                    total,
                }
            })
            .collect();
        entries.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));

        Self { entries }
    }
}
