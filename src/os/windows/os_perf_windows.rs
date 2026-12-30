//! Port of OpenJDK 25 HotSpot `os/windows/os_perf_windows.cpp`.
//!
//! Windows OS performance counters (`CPUPerformanceInterface`,
//! `SystemProcessInterface`, `NetworkPerformanceInterface`) backed by
//! `GetSystemTimes`, `GetProcessTimes`, `PdhDll`, and `IphlpDll`.

use std::ffi::c_void;

use super::iphlp_interface::IphlpDll;
use super::pdh_interface::PdhDll;

pub type Handle = *mut c_void;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct FileTime {
    pub low: u32,
    pub high: u32,
}

impl FileTime {
    #[inline]
    pub fn ticks(self) -> u64 {
        ((self.high as u64) << 32) | (self.low as u64)
    }
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentProcess() -> Handle;
    fn GetCurrentProcessId() -> u32;
    fn GetSystemTimes(
        lp_idle_time: *mut FileTime,
        lp_kernel_time: *mut FileTime,
        lp_user_time: *mut FileTime,
    ) -> i32;
    fn GetProcessTimes(
        h_process: Handle,
        lp_creation_time: *mut FileTime,
        lp_exit_time: *mut FileTime,
        lp_kernel_time: *mut FileTime,
        lp_user_time: *mut FileTime,
    ) -> i32;
}

/// Snapshot of system and process CPU times (100ns ticks).
#[derive(Debug, Clone, Copy, Default)]
pub struct CpuLoadSample {
    pub sys_idle: u64,
    pub sys_kernel: u64,
    pub sys_user: u64,
    pub proc_kernel: u64,
    pub proc_user: u64,
}

/// Port of HotSpot `CPUPerformanceInterface` (`os_perf_windows.cpp`).
pub struct CpuPerformanceInterface {
    initialized: bool,
    last_sample: Option<CpuLoadSample>,
}

impl CpuPerformanceInterface {
    pub fn new() -> Self {
        Self {
            initialized: false,
            last_sample: None,
        }
    }

    pub fn initialize(&mut self) -> bool {
        let _ = PdhDll::pdh_attach();
        self.last_sample = Self::take_sample();
        self.initialized = self.last_sample.is_some();
        self.initialized
    }

    fn take_sample() -> Option<CpuLoadSample> {
        let mut s_idle = FileTime::default();
        let mut s_kernel = FileTime::default();
        let mut s_user = FileTime::default();
        if unsafe { GetSystemTimes(&mut s_idle, &mut s_kernel, &mut s_user) } == 0 {
            return None;
        }
        let mut p_create = FileTime::default();
        let mut p_exit = FileTime::default();
        let mut p_kernel = FileTime::default();
        let mut p_user = FileTime::default();
        if unsafe {
            GetProcessTimes(
                GetCurrentProcess(),
                &mut p_create,
                &mut p_exit,
                &mut p_kernel,
                &mut p_user,
            )
        } == 0
        {
            return None;
        }
        Some(CpuLoadSample {
            sys_idle: s_idle.ticks(),
            sys_kernel: s_kernel.ticks(),
            sys_user: s_user.ticks(),
            proc_kernel: p_kernel.ticks(),
            proc_user: p_user.ticks(),
        })
    }

    /// Returns `(jvm_user_load, jvm_kernel_load, system_total_load)` in `[0.0, 1.0]`.
    pub fn cpu_loads_process(&mut self) -> Option<(f64, f64, f64)> {
        let curr = Self::take_sample()?;
        let prev = self.last_sample.replace(curr)?;

        let d_idle = curr.sys_idle.saturating_sub(prev.sys_idle) as f64;
        let d_sys_kernel = curr.sys_kernel.saturating_sub(prev.sys_kernel) as f64;
        let d_sys_user = curr.sys_user.saturating_sub(prev.sys_user) as f64;
        let total_sys = d_sys_kernel + d_sys_user;
        if total_sys <= 0.0 {
            return Some((0.0, 0.0, 0.0));
        }

        let d_proc_user = curr.proc_user.saturating_sub(prev.proc_user) as f64;
        let d_proc_kernel = curr.proc_kernel.saturating_sub(prev.proc_kernel) as f64;

        let jvm_user = (d_proc_user / total_sys).clamp(0.0, 1.0);
        let jvm_kernel = (d_proc_kernel / total_sys).clamp(0.0, 1.0);
        let sys_total = ((total_sys - d_idle) / total_sys).clamp(0.0, 1.0);
        Some((jvm_user, jvm_kernel, sys_total))
    }
}

impl Default for CpuPerformanceInterface {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for CpuPerformanceInterface {
    fn drop(&mut self) {
        if self.initialized {
            PdhDll::pdh_detach();
        }
    }
}

/// Port of HotSpot `SystemProcessInterface` (`os_perf_windows.cpp`).
pub struct SystemProcessInterface;

impl SystemProcessInterface {
    pub fn current_pid() -> u32 {
        unsafe { GetCurrentProcessId() }
    }
}

/// Port of HotSpot `NetworkPerformanceInterface` (`os_perf_windows.cpp`).
pub struct NetworkPerformanceInterface {
    attached: bool,
}

impl NetworkPerformanceInterface {
    pub fn new() -> Self {
        Self { attached: false }
    }

    pub fn initialize(&mut self) -> bool {
        self.attached = IphlpDll::iphlp_attach();
        self.attached
    }

    pub fn is_available(&self) -> bool {
        self.attached
    }
}

impl Default for NetworkPerformanceInterface {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for NetworkPerformanceInterface {
    fn drop(&mut self) {
        if self.attached {
            IphlpDll::iphlp_detach();
        }
    }
}
