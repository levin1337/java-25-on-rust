/*
 * Port of OpenJDK 25 HotSpot os_perf (share/runtime/os_perf.hpp)
 *
 * OS-level CPU load, process, and network performance query interfaces
 * used by JFR and management MXBeans.
 */

#[derive(Debug, Clone, Default)]
pub struct CpuInformation {
    pub number_of_cpus: u32,
    pub number_of_cores: u32,
    pub number_of_sockets: u32,
    pub cpu_name: String,
    pub cpu_description: String,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CpuTimeStampCounter {
    pub ticks: u64,
    pub frequency_hz: u64,
}

pub struct CpuPerformanceInterface;

impl CpuPerformanceInterface {
    pub fn cpu_information() -> CpuInformation {
        let cpus = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(1);
        CpuInformation {
            number_of_cpus: cpus,
            number_of_cores: cpus,
            number_of_sockets: 1,
            cpu_name: std::env::consts::ARCH.to_string(),
            cpu_description: format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
        }
    }

    pub fn cpu_load(_which_logical_cpu: i32) -> f64 {
        0.0
    }

    pub fn cpu_load_total_process() -> f64 {
        0.0
    }
}

pub struct SystemProcessInterface;

impl SystemProcessInterface {
    pub fn current_pid() -> u32 {
        std::process::id()
    }
}

#[derive(Debug, Clone, Default)]
pub struct NetworkInterfaceStats {
    pub name: String,
    pub bytes_in: u64,
    pub bytes_out: u64,
}

pub struct NetworkPerformanceInterface;

impl NetworkPerformanceInterface {
    pub fn network_utilization() -> Vec<NetworkInterfaceStats> {
        Vec::new()
    }
}
