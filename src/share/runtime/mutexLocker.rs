/*
 * Port of OpenJDK 25 HotSpot MutexLocker & global VM mutexes
 * (share/runtime/mutexLocker.hpp / mutexLocker.cpp)
 *
 * Provides RAII `MutexLocker` / `ConditionalMutexLocker` guards and the
 * standard global HotSpot VM locks (`Threads_lock`, `Safepoint_lock`,
 * `VMOperation_lock`, `Service_lock`, `Notification_lock`, `PeriodicTask_lock`,
 * `Compile_lock`, `SystemDictionary_lock`, `Heap_lock`, `CodeCache_lock`).
 */

use super::mutex::{LockRank, Monitor, Mutex, SafepointCheckFlag};
use std::sync::OnceLock;

/// RAII guard for a `Mutex` (mirroring HotSpot `MutexLocker`).
pub struct MutexLocker<'a> {
    mutex: Option<&'a Mutex>,
}

impl<'a> MutexLocker<'a> {
    pub fn new(mutex: &'a Mutex, _flag: SafepointCheckFlag) -> Self {
        mutex.lock();
        Self { mutex: Some(mutex) }
    }

    pub fn new_optional(mutex: Option<&'a Mutex>, _flag: SafepointCheckFlag) -> Self {
        if let Some(m) = mutex {
            m.lock();
        }
        Self { mutex }
    }
}

impl Drop for MutexLocker<'_> {
    fn drop(&mut self) {
        if let Some(m) = self.mutex.take() {
            m.unlock();
        }
    }
}

/// RAII guard for a `Monitor` (mirroring HotSpot `MonitorLocker`).
pub struct MonitorLocker<'a> {
    monitor: &'a Monitor,
}

impl<'a> MonitorLocker<'a> {
    pub fn new(monitor: &'a Monitor, _flag: SafepointCheckFlag) -> Self {
        monitor.lock();
        Self { monitor }
    }

    pub fn wait(&self, timeout_ms: u64) -> bool {
        self.monitor.wait(timeout_ms)
    }

    pub fn notify(&self) {
        self.monitor.notify();
    }

    pub fn notify_all(&self) {
        self.monitor.notify_all();
    }
}

impl Drop for MonitorLocker<'_> {
    fn drop(&mut self) {
        self.monitor.unlock();
    }
}

/// Conditional RAII lock guard (mirroring HotSpot `ConditionalMutexLocker`).
pub struct ConditionalMutexLocker<'a> {
    mutex: Option<&'a Mutex>,
}

impl<'a> ConditionalMutexLocker<'a> {
    pub fn new(mutex: &'a Mutex, condition: bool, _flag: SafepointCheckFlag) -> Self {
        if condition {
            mutex.lock();
            Self { mutex: Some(mutex) }
        } else {
            Self { mutex: None }
        }
    }
}

impl Drop for ConditionalMutexLocker<'_> {
    fn drop(&mut self) {
        if let Some(m) = self.mutex.take() {
            m.unlock();
        }
    }
}

/// Standard HotSpot global VM mutexes/monitors initialized via `mutex_init()`.
pub struct GlobalLocks {
    pub Threads_lock: Monitor,
    pub Safepoint_lock: Monitor,
    pub VMOperation_lock: Monitor,
    pub Service_lock: Monitor,
    pub Notification_lock: Monitor,
    pub PeriodicTask_lock: Monitor,
    pub Compile_lock: Mutex,
    pub SystemDictionary_lock: Monitor,
    pub Heap_lock: Monitor,
    pub CodeCache_lock: Mutex,
    pub Tty_lock: Mutex,
}

static GLOBAL_LOCKS: OnceLock<GlobalLocks> = OnceLock::new();

impl GlobalLocks {
    pub fn global() -> &'static Self {
        GLOBAL_LOCKS.get_or_init(|| Self {
            Threads_lock: Monitor::new(LockRank::Safepoint, "Threads_lock", true),
            Safepoint_lock: Monitor::new(LockRank::NoSafepoint, "Safepoint_lock", true),
            VMOperation_lock: Monitor::new(LockRank::Safepoint, "VMOperation_lock", true),
            Service_lock: Monitor::new(LockRank::Service, "Service_lock", true),
            Notification_lock: Monitor::new(LockRank::Service, "Notification_lock", true),
            PeriodicTask_lock: Monitor::new(LockRank::NoSafepoint, "PeriodicTask_lock", true),
            Compile_lock: Mutex::new(LockRank::Safepoint, "Compile_lock", false),
            SystemDictionary_lock: Monitor::new(LockRank::Safepoint, "SystemDictionary_lock", false),
            Heap_lock: Monitor::new(LockRank::Safepoint, "Heap_lock", false),
            CodeCache_lock: Mutex::new(LockRank::NoSafepoint, "CodeCache_lock", true),
            Tty_lock: Mutex::new(LockRank::Tty, "Tty_lock", true),
        })
    }
}

pub fn mutex_init() {
    let _ = GlobalLocks::global();
}

pub fn assert_locked_or_safepoint(lock: &Mutex) {
    debug_assert!(
        lock.owned_by_self() || super::safepoint::SafepointSynchronize::global().is_at_safepoint(),
        "must own lock {} or be at safepoint",
        lock.name()
    );
}
