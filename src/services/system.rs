use crate::models::{
    AppState, CpuInfo, DiskInfo, DiskIoInfo, MemoryInfo, NetworkInfo, ProcessInfo, SystemInfo,
};
use std::collections::HashMap;
use sysinfo::{Disks, Networks, ProcessRefreshKind, System};
use std::time::Instant;

pub struct SystemService {
    system: System,
    networks: Networks,
    disks: Disks,
    last_disk_check: Instant,
    last_network_check: Instant,
    last_disk_io: u64,
    last_network_rx: u64,
    last_network_tx: u64,
}

impl SystemService {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();

        let networks = Networks::new_with_refreshed_list();
        let disks = Disks::new_with_refreshed_list();

        Self {
            system,
            networks,
            disks,
            last_disk_check: Instant::now(),
            last_network_check: Instant::now(),
            last_disk_io: 0,
            last_network_rx: 0,
            last_network_tx: 0,
        }
    }

    pub fn collect(&mut self, state: &mut AppState) {
        self.system.refresh_all();
        self.networks.refresh();
        self.disks.refresh();

        self.collect_system_info(&mut state.system);
        self.collect_cpu_info(&mut state.cpu);
        self.collect_memory_info(&mut state.memory);
        self.collect_disk_info(&mut state.disks, &mut state.disk_io);
        self.collect_network_info(&mut state.network);
        self.collect_processes(&mut state.processes);
    }

    fn collect_system_info(&self, info: &mut SystemInfo) {
        info.os_name = System::name().unwrap_or_else(|| "Unknown".to_string());
        info.hostname = System::host_name().unwrap_or_else(|| "Unknown".to_string());
        info.kernel_version = System::kernel_version().unwrap_or_else(|| "Unknown".to_string());
        info.uptime = System::uptime();
        
        if let Some(cpu) = self.system.cpus().first() {
            info.cpu_brand = cpu.brand().to_string();
        } else {
            info.cpu_brand = "Unknown".to_string();
        }
        
        info.cpu_count = self.system.cpus().len();
    }

    fn collect_cpu_info(&self, info: &mut CpuInfo) {
        let usage = self.system.global_cpu_usage();
        info.overall_usage = usage;

        info.per_core_usage = self.system.cpus().iter()
            .map(|cpu| cpu.cpu_usage())
            .collect();

        info.history.remove(0);
        info.history.push(usage);
    }

    fn collect_memory_info(&self, info: &mut MemoryInfo) {
        info.total = self.system.total_memory();
        info.used = self.system.used_memory();
        info.free = self.system.available_memory();
        
        info.usage_percent = if info.total > 0 {
            (info.used as f32 / info.total as f32) * 100.0
        } else {
            0.0
        };
    }

    fn collect_disk_info(&mut self, disks: &mut Vec<DiskInfo>, disk_io: &mut DiskIoInfo) {
        disks.clear();
        
        for disk in self.disks.list() {
            let total = disk.total_space();
            let available = disk.available_space();
            let used = total.saturating_sub(available);
            
            disks.push(DiskInfo {
                mount_point: disk.mount_point().to_string_lossy().to_string(),
                total,
                used,
                available,
                usage_percent: if total > 0 {
                    (used as f32 / total as f32) * 100.0
                } else {
                    0.0
                },
            });
        }

        let mut total_read: u64 = 0;
        let mut total_write: u64 = 0;

        for (_name, data) in self.networks.list() {
            total_read += data.total_received();
            total_write += data.total_transmitted();
        }

        let now = Instant::now();
        let elapsed = now.duration_since(self.last_disk_check).as_secs_f64();

        if elapsed > 0.0 {
            let read_delta = total_read.saturating_sub(self.last_disk_io);
            disk_io.read_speed = read_delta as f64 / elapsed;
        }

        self.last_disk_io = total_read;
        self.last_disk_check = now;

        disk_io.read_history.remove(0);
        disk_io.read_history.push(disk_io.read_speed);
    }

    fn collect_network_info(&mut self, info: &mut NetworkInfo) {
        let mut total_rx: u64 = 0;
        let mut total_tx: u64 = 0;

        for (_name, data) in self.networks.list() {
            total_rx += data.total_received();
            total_tx += data.total_transmitted();
        }

        let now = Instant::now();
        let elapsed = now.duration_since(self.last_network_check).as_secs_f64();

        if elapsed > 0.0 {
            let rx_delta = total_rx.saturating_sub(self.last_network_rx);
            let tx_delta = total_tx.saturating_sub(self.last_network_tx);
            
            info.receive_speed = rx_delta as f64 / elapsed;
            info.transmit_speed = tx_delta as f64 / elapsed;
        }

        info.total_received = total_rx;
        info.total_transmitted = total_tx;

        info.receive_history.remove(0);
        info.receive_history.push(info.receive_speed);
        info.transmit_history.remove(0);
        info.transmit_history.push(info.transmit_speed);

        self.last_network_rx = total_rx;
        self.last_network_tx = total_tx;
        self.last_network_check = now;
    }

    fn collect_processes(&mut self, processes: &mut Vec<ProcessInfo>) {
        processes.clear();
        
        let mut proc_list: Vec<ProcessInfo> = self.system.processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string_lossy().to_string(),
                cpu_usage: process.cpu_usage(),
                memory_usage: process.memory(),
            })
            .collect();

        proc_list.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal));
        
        processes.extend(proc_list.into_iter().take(8));
    }
}

impl Default for SystemService {
    fn default() -> Self {
        Self::new()
    }
}
