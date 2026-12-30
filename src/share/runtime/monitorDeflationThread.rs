/*
 * Port of OpenJDK 25 HotSpot MonitorDeflationThread
 * (share/runtime/monitorDeflationThread.hpp / monitorDeflationThread.cpp)
 *
 * Dedicated background runtime thread responsible for asynchronous deflation
 * of idle inflated `ObjectMonitor` instances.
 */

use super::globals::RuntimeGlobals;
use super::lightweightSynchronizer::LightweightSynchronizer;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

pub struct MonitorDeflationThread {
    running: AtomicBool,
    should_terminate: AtomicBool,
    deflation_cycles: AtomicU64,
    total_deflated: AtomicU64,
}

static MONITOR_DEFLATION_THREAD: OnceLock<MonitorDeflationThread> = OnceLock::new();

impl MonitorDeflationThread {
    pub fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            should_terminate: AtomicBool::new(false),
            deflation_cycles: AtomicU64::new(0),
            total_deflated: AtomicU64::new(0),
        }
    }

    pub fn global() -> &'static Self {
        MONITOR_DEFLATION_THREAD.get_or_init(Self::new)
    }

    pub fn initialize() {
        let inst = Self::global();
        inst.running.store(true, Ordering::Release);
        inst.should_terminate.store(false, Ordering::Release);
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn request_termination(&self) {
        self.should_terminate.store(true, Ordering::Release);
        self.running.store(false, Ordering::Release);
    }

    /// Executes a single asynchronous monitor deflation pass.
    pub fn deflate_pass(&self) -> usize {
        let max_deflate = RuntimeGlobals::monitor_deflation_max().max(1) as usize;
        let deflated = LightweightSynchronizer::deflate_idle_monitors(max_deflate);
        self.deflation_cycles.fetch_add(1, Ordering::Relaxed);
        self.total_deflated
            .fetch_add(deflated as u64, Ordering::Relaxed);
        deflated
    }

    pub fn deflation_cycles(&self) -> u64 {
        self.deflation_cycles.load(Ordering::Relaxed)
    }

    pub fn total_deflated(&self) -> u64 {
        self.total_deflated.load(Ordering::Relaxed)
    }

    pub fn is_monitor_deflation_thread(&self) -> bool {
        true
    }
}

impl Default for MonitorDeflationThread {
    fn default() -> Self {
        Self::new()
    }
}
