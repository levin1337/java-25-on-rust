/*
 * Port of OpenJDK 25 HotSpot ThreadService
 * (share/services/threadService.hpp / threadService.cpp)
 */

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering};

static TOTAL_THREADS_COUNT: AtomicI64 = AtomicI64::new(0);
static LIVE_THREADS_COUNT: AtomicI32 = AtomicI32::new(0);
static PEAK_THREADS_COUNT: AtomicI64 = AtomicI64::new(0);
static DAEMON_THREADS_COUNT: AtomicI32 = AtomicI32::new(0);
static EXITED_ALLOCATED_BYTES: AtomicI64 = AtomicI64::new(0);

static CONTENTION_MONITORING_ENABLED: AtomicBool = AtomicBool::new(false);
static THREAD_CPU_TIME_ENABLED: AtomicBool = AtomicBool::new(true);
static THREAD_ALLOCATED_MEMORY_ENABLED: AtomicBool = AtomicBool::new(true);

/// Snapshot of a single Java thread (`ThreadSnapshot`).
#[derive(Clone, Debug)]
pub struct ThreadSnapshot {
    pub thread_id: i64,
    pub thread_name: String,
    pub is_daemon: bool,
    pub priority: i32,
    pub state: i32,
    pub blocked_count: i64,
    pub blocked_time_ms: i64,
    pub waited_count: i64,
    pub waited_time_ms: i64,
    pub lock_owner_id: i64,
    pub lock_name: Option<String>,
    pub stack_trace: Vec<String>,
}

/// Detected deadlock cycle (`DeadlockCycle`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeadlockCycle {
    pub thread_ids: Vec<i64>,
}

/// Aggregated thread dump (`ThreadDumpResult`).
#[derive(Clone, Debug, Default)]
pub struct ThreadDumpResult {
    pub snapshots: Vec<ThreadSnapshot>,
}

impl ThreadDumpResult {
    pub fn add_thread_snapshot(&mut self, snap: ThreadSnapshot) {
        self.snapshots.push(snap);
    }

    pub fn num_threads(&self) -> usize {
        self.snapshots.len()
    }
}

/// Port of HotSpot `ThreadService`.
pub struct ThreadService;

impl ThreadService {
    pub fn init() {}

    pub fn add_thread(daemon: bool) {
        TOTAL_THREADS_COUNT.fetch_add(1, Ordering::Relaxed);
        let live = LIVE_THREADS_COUNT.fetch_add(1, Ordering::AcqRel) + 1;
        if daemon {
            DAEMON_THREADS_COUNT.fetch_add(1, Ordering::AcqRel);
        }
        let mut peak = PEAK_THREADS_COUNT.load(Ordering::Relaxed);
        while (live as i64) > peak {
            match PEAK_THREADS_COUNT.compare_exchange_weak(
                peak,
                live as i64,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => break,
                Err(cur) => peak = cur,
            }
        }
    }

    pub fn remove_thread(daemon: bool) {
        LIVE_THREADS_COUNT.fetch_sub(1, Ordering::AcqRel);
        if daemon {
            DAEMON_THREADS_COUNT.fetch_sub(1, Ordering::AcqRel);
        }
    }

    pub fn current_thread_exiting(daemon: bool) {
        Self::remove_thread(daemon);
    }

    pub fn get_total_thread_count() -> i64 {
        TOTAL_THREADS_COUNT.load(Ordering::Relaxed)
    }

    pub fn get_peak_thread_count() -> i64 {
        PEAK_THREADS_COUNT.load(Ordering::Relaxed)
    }

    pub fn get_live_thread_count() -> i32 {
        LIVE_THREADS_COUNT.load(Ordering::Acquire)
    }

    pub fn get_daemon_thread_count() -> i32 {
        DAEMON_THREADS_COUNT.load(Ordering::Acquire)
    }

    pub fn reset_peak_thread_count() -> i64 {
        let cur = LIVE_THREADS_COUNT.load(Ordering::Acquire) as i64;
        PEAK_THREADS_COUNT.swap(cur, Ordering::AcqRel)
    }

    pub fn set_thread_monitoring_contention(flag: bool) -> bool {
        CONTENTION_MONITORING_ENABLED.swap(flag, Ordering::AcqRel)
    }

    pub fn is_thread_monitoring_contention() -> bool {
        CONTENTION_MONITORING_ENABLED.load(Ordering::Acquire)
    }

    pub fn set_thread_cpu_time_enabled(flag: bool) -> bool {
        THREAD_CPU_TIME_ENABLED.swap(flag, Ordering::AcqRel)
    }

    pub fn is_thread_cpu_time_enabled() -> bool {
        THREAD_CPU_TIME_ENABLED.load(Ordering::Acquire)
    }

    pub fn set_thread_allocated_memory_enabled(flag: bool) -> bool {
        THREAD_ALLOCATED_MEMORY_ENABLED.swap(flag, Ordering::AcqRel)
    }

    pub fn is_thread_allocated_memory_enabled() -> bool {
        THREAD_ALLOCATED_MEMORY_ENABLED.load(Ordering::Acquire)
    }

    pub fn exited_allocated_bytes() -> i64 {
        EXITED_ALLOCATED_BYTES.load(Ordering::Acquire)
    }

    pub fn incr_exited_allocated_bytes(size: i64) {
        EXITED_ALLOCATED_BYTES.fetch_add(size, Ordering::AcqRel);
    }

    /// Cycle detection over `thread_id -> lock_owner_id` edges (`ThreadService::find_deadlocks`).
    pub fn find_deadlocks(snapshots: &[ThreadSnapshot]) -> Vec<DeadlockCycle> {
        let waiting_on: HashMap<i64, i64> = snapshots
            .iter()
            .filter(|s| s.lock_owner_id > 0)
            .map(|s| (s.thread_id, s.lock_owner_id))
            .collect();

        let mut visited_global = HashSet::new();
        let mut cycles = Vec::new();

        for &start in waiting_on.keys() {
            if visited_global.contains(&start) {
                continue;
            }
            let mut path = Vec::new();
            let mut index_in_path = HashMap::new();
            let mut cur = start;
            while let Some(&next) = waiting_on.get(&cur) {
                if let Some(&pos) = index_in_path.get(&cur) {
                    cycles.push(DeadlockCycle {
                        thread_ids: path[pos..].to_vec(),
                    });
                    break;
                }
                if visited_global.contains(&cur) {
                    break;
                }
                index_in_path.insert(cur, path.len());
                path.push(cur);
                visited_global.insert(cur);
                cur = next;
            }
        }
        cycles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_service_detects_two_thread_deadlock() {
        let snaps = vec![
            ThreadSnapshot {
                thread_id: 1,
                thread_name: "T1".into(),
                is_daemon: false,
                priority: 5,
                state: 0,
                blocked_count: 1,
                blocked_time_ms: 0,
                waited_count: 0,
                waited_time_ms: 0,
                lock_owner_id: 2,
                lock_name: Some("L2".into()),
                stack_trace: vec![],
            },
            ThreadSnapshot {
                thread_id: 2,
                thread_name: "T2".into(),
                is_daemon: false,
                priority: 5,
                state: 0,
                blocked_count: 1,
                blocked_time_ms: 0,
                waited_count: 0,
                waited_time_ms: 0,
                lock_owner_id: 1,
                lock_name: Some("L1".into()),
                stack_trace: vec![],
            },
        ];
        let cycles = ThreadService::find_deadlocks(&snaps);
        assert_eq!(cycles.len(), 1);
        assert_eq!(cycles[0].thread_ids.len(), 2);
    }
}
