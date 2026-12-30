/*
 * Port of OpenJDK 25 HotSpot CPUTimeCounters
 * (share/runtime/cpuTimeCounters.hpp / cpuTimeCounters.cpp)
 *
 * Tracks per-subsystem CPU time in hsperfdata (`PerfCounter`) for GC workers,
 * concurrent marking, refinement, service, VM thread, and string deduplication,
 * and aggregates GC thread CPU time into `sun.threads.cpu_time.gc_total`.
 */

use super::perfData::{CounterNS, PerfDataManager, PerfLongCounter};
use super::perfDataTypes::PerfUnits;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// HotSpot `CPUTimeGroups::CPUTimeType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum CPUTimeType {
    GcTotal = 0,
    GcParallelWorkers = 1,
    GcConcMark = 2,
    GcConcRefine = 3,
    GcService = 4,
    Vm = 5,
    ConcDedup = 6,
}

impl CPUTimeType {
    pub const COUNT: usize = 7;

    pub const fn to_str(self) -> &'static str {
        match self {
            Self::GcTotal => "gc_total",
            Self::GcParallelWorkers => "gc_parallel_workers",
            Self::GcConcMark => "gc_conc_mark",
            Self::GcConcRefine => "gc_conc_refine",
            Self::GcService => "gc_service",
            Self::Vm => "vm",
            Self::ConcDedup => "conc_dedup",
        }
    }

    pub const fn is_gc_counter(self) -> bool {
        matches!(
            self,
            Self::GcParallelWorkers | Self::GcConcMark | Self::GcConcRefine | Self::GcService
        )
    }
}

/// HotSpot `CPUTimeGroups` helper namespace.
pub struct CPUTimeGroups;

impl CPUTimeGroups {
    #[inline]
    pub const fn to_string(val: CPUTimeType) -> &'static str {
        val.to_str()
    }

    #[inline]
    pub const fn is_gc_counter(val: CPUTimeType) -> bool {
        val.is_gc_counter()
    }
}

struct CPUTimeCountersState {
    counters: [Option<Arc<PerfLongCounter>>; CPUTimeType::COUNT],
    gc_total_diff: AtomicI64,
}

impl CPUTimeCountersState {
    fn new() -> Self {
        Self {
            counters: std::array::from_fn(|_| None),
            gc_total_diff: AtomicI64::new(0),
        }
    }
}

fn instance() -> &'static Mutex<CPUTimeCountersState> {
    static INST: OnceLock<Mutex<CPUTimeCountersState>> = OnceLock::new();
    INST.get_or_init(|| Mutex::new(CPUTimeCountersState::new()))
}

/// HotSpot `CPUTimeCounters` singleton facade.
pub struct CPUTimeCounters;

impl CPUTimeCounters {
    pub fn initialize() {
        Self::create_counter_in_ns(CounterNS::SunThreadsCpuTime, CPUTimeType::GcTotal);
    }

    pub fn create_counter(kind: CPUTimeType) {
        Self::create_counter_in_ns(CounterNS::SunThreadsCpuTime, kind);
    }

    fn create_counter_in_ns(ns: CounterNS, kind: CPUTimeType) {
        let mut guard = instance().lock().unwrap();
        let idx = kind as usize;
        if guard.counters[idx].is_none() {
            let ctr = PerfDataManager::create_counter(ns, kind.to_str(), PerfUnits::Ticks, 0);
            guard.counters[idx] = Some(ctr);
        }
    }

    pub fn get_counter(kind: CPUTimeType) -> Option<Arc<PerfLongCounter>> {
        instance().lock().unwrap().counters[kind as usize].clone()
    }

    pub fn update_counter(kind: CPUTimeType, total: i64) {
        let guard = instance().lock().unwrap();
        if let Some(ctr) = &guard.counters[kind as usize] {
            let prev = ctr.get_value();
            let diff = total.saturating_sub(prev);
            if diff > 0 {
                ctr.add(diff);
                if kind.is_gc_counter() {
                    guard.gc_total_diff.fetch_add(diff, Ordering::AcqRel);
                }
            }
        }
    }

    /// Publishes accumulated GC CPU time diff into `gc_total`.
    pub fn publish_gc_total_cpu_time() {
        let guard = instance().lock().unwrap();
        let diff = guard.gc_total_diff.swap(0, Ordering::AcqRel);
        if diff > 0 {
            if let Some(ctr) = &guard.counters[CPUTimeType::GcTotal as usize] {
                ctr.add(diff);
            }
        }
    }
}

/// Closure accumulating CPU time across a set of threads (`ThreadTotalCPUTimeClosure`).
#[derive(Debug)]
pub struct ThreadTotalCPUTimeClosure {
    total: i64,
    kind: CPUTimeType,
}

impl ThreadTotalCPUTimeClosure {
    pub fn new(kind: CPUTimeType) -> Self {
        Self { total: 0, kind }
    }

    pub fn add_thread_cpu_time(&mut self, cpu_time_ns: i64) {
        if cpu_time_ns > 0 {
            self.total = self.total.saturating_add(cpu_time_ns);
        }
    }

    #[inline]
    pub fn total(&self) -> i64 {
        self.total
    }
}

impl Drop for ThreadTotalCPUTimeClosure {
    fn drop(&mut self) {
        CPUTimeCounters::update_counter(self.kind, self.total);
    }
}
