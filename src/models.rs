use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Panel {
    #[default]
    System,
    Cpu,
    Memory,
    Disk,
    Network,
}

impl Panel {
    pub fn next(self) -> Self {
        match self {
            Panel::System => Panel::Cpu,
            Panel::Cpu => Panel::Memory,
            Panel::Memory => Panel::Disk,
            Panel::Disk => Panel::Network,
            Panel::Network => Panel::System,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Panel::System => Panel::Network,
            Panel::Cpu => Panel::System,
            Panel::Memory => Panel::Cpu,
            Panel::Disk => Panel::Memory,
            Panel::Network => Panel::Disk,
        }
    }

    pub fn title(&self) -> &str {
        match self {
            Panel::System => " SYSTEM ",
            Panel::Cpu => " CPU ",
            Panel::Memory => " MEMORY ",
            Panel::Disk => " DISK ",
            Panel::Network => " NETWORK ",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SystemInfo {
    pub os_name: String,
    pub hostname: String,
    pub kernel_version: String,
    pub uptime: u64,
    pub cpu_brand: String,
    pub cpu_count: usize,
}

#[derive(Debug, Clone)]
pub struct CpuInfo {
    pub overall_usage: f32,
    pub per_core_usage: Vec<f32>,
    pub history: Vec<f32>,
}

impl Default for CpuInfo {
    fn default() -> Self {
        Self {
            overall_usage: 0.0,
            per_core_usage: Vec::new(),
            history: vec![0.0; 60],
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct MemoryInfo {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub usage_percent: f32,
}

#[derive(Debug, Clone, Default)]
pub struct DiskInfo {
    pub mount_point: String,
    pub total: u64,
    pub used: u64,
    pub available: u64,
    pub usage_percent: f32,
}

#[derive(Debug, Clone)]
pub struct DiskIoInfo {
    pub read_bytes: u64,
    pub write_bytes: u64,
    pub read_speed: f64,
    pub write_speed: f64,
    pub read_history: Vec<f64>,
    pub write_history: Vec<f64>,
}

impl Default for DiskIoInfo {
    fn default() -> Self {
        Self {
            read_bytes: 0,
            write_bytes: 0,
            read_speed: 0.0,
            write_speed: 0.0,
            read_history: vec![0.0; 30],
            write_history: vec![0.0; 30],
        }
    }
}

impl DiskIoInfo {
    pub fn new() -> Self {
        Self {
            read_bytes: 0,
            write_bytes: 0,
            read_speed: 0.0,
            write_speed: 0.0,
            read_history: vec![0.0; 30],
            write_history: vec![0.0; 30],
        }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkInfo {
    pub total_received: u64,
    pub total_transmitted: u64,
    pub receive_speed: f64,
    pub transmit_speed: f64,
    pub receive_history: Vec<f64>,
    pub transmit_history: Vec<f64>,
}

impl Default for NetworkInfo {
    fn default() -> Self {
        Self {
            total_received: 0,
            total_transmitted: 0,
            receive_speed: 0.0,
            transmit_speed: 0.0,
            receive_history: vec![0.0; 30],
            transmit_history: vec![0.0; 30],
        }
    }
}

impl NetworkInfo {
    pub fn new() -> Self {
        Self {
            total_received: 0,
            total_transmitted: 0,
            receive_speed: 0.0,
            transmit_speed: 0.0,
            receive_history: vec![0.0; 30],
            transmit_history: vec![0.0; 30],
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory_usage: u64,
}

#[derive(Debug, Clone, Default)]
pub struct AppState {
    pub system: SystemInfo,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub disks: Vec<DiskInfo>,
    pub disk_io: DiskIoInfo,
    pub network: NetworkInfo,
    pub processes: Vec<ProcessInfo>,
    pub focused_panel: Panel,
    pub show_help: bool,
}
