/*
 * Port of OpenJDK 25 HotSpot os_perf (share/runtime/os_perf.hpp)
 *
 * Re-exports and extends OS performance interfaces for CPU, process, and network metrics.
 */

pub use super::osInfo::{
    CpuInformation, CpuPerformanceInterface, CpuTimeStampCounter, NetworkInterfaceStats,
    NetworkPerformanceInterface, SystemProcessInterface,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum OSReturn {
    Ok = 0,
    Err = -1,
    Timeout = -2,
    Intr = -3,
}
