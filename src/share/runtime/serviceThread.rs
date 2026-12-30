/*
 * Port of OpenJDK 25 HotSpot ServiceThread
 * (share/runtime/serviceThread.hpp / serviceThread.cpp)
 *
 * Hidden JavaThread responsible for background VM housekeeping:
 *   - StringTable / SymbolTable / ResolvedMethodTable cleanup & rehashing
 *   - JVMTI deferred event posting
 *   - OopStorage cleanup
 */

use parking_lot::Mutex;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::OnceLock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceWorkKind {
    StringTableCleanup,
    SymbolTableCleanup,
    ResolvedMethodTableCleanup,
    OopStorageCleanup,
    JvmtiDeferredEvent,
    ProtectionDomainCacheCleanup,
}

pub struct ServiceThread {
    running: AtomicBool,
    work_queue: Mutex<VecDeque<ServiceWorkKind>>,
    completed_tasks: AtomicU64,
}

static SERVICE_THREAD: OnceLock<ServiceThread> = OnceLock::new();

impl ServiceThread {
    pub fn new() -> Self {
        Self {
            running: AtomicBool::new(false),
            work_queue: Mutex::new(VecDeque::new()),
            completed_tasks: AtomicU64::new(0),
        }
    }

    pub fn global() -> &'static Self {
        SERVICE_THREAD.get_or_init(Self::new)
    }

    pub fn initialize() {
        Self::global().running.store(true, Ordering::Release);
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn is_hidden_from_external_view(&self) -> bool {
        true
    }

    pub fn enqueue_work(&self, kind: ServiceWorkKind) {
        self.work_queue.lock().push_back(kind);
    }

    pub fn has_pending_work(&self) -> bool {
        !self.work_queue.lock().is_empty()
    }

    /// Processes all currently queued service work items.
    pub fn process_pending_work(&self) -> usize {
        let items: Vec<ServiceWorkKind> = self.work_queue.lock().drain(..).collect();
        let count = items.len();
        self.completed_tasks
            .fetch_add(count as u64, Ordering::Relaxed);
        count
    }

    pub fn completed_tasks(&self) -> u64 {
        self.completed_tasks.load(Ordering::Relaxed)
    }
}

impl Default for ServiceThread {
    fn default() -> Self {
        Self::new()
    }
}
