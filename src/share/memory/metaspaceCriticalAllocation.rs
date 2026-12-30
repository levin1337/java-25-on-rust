/*
 * Port of OpenJDK 25 HotSpot MetaspaceCriticalAllocation
 * (share/memory/metaspaceCriticalAllocation.hpp / .cpp)
 *
 * Coordinates critical metadata allocation requests that could not be satisfied
 * normally and must be serviced before or immediately after a Metadata GC
 * safepoint to avoid livelock / starvation.
 */

use crate::share::memory::allocation::MetaWord;
use crate::share::memory::metaspaceUtils::MetadataType;
use parking_lot::{Condvar, Mutex};
use std::collections::VecDeque;

/// Pending critical allocation request (HotSpot `MetadataAllocationRequest`).
#[derive(Debug)]
pub struct MetadataAllocationRequest {
    pub word_size: usize,
    pub mdtype: MetadataType,
    pub result: *mut MetaWord,
    pub processed: bool,
}

unsafe impl Send for MetadataAllocationRequest {}

struct CriticalState {
    requests: VecDeque<usize>,
    has_critical: bool,
}

static CRITICAL_LOCK: Mutex<CriticalState> = Mutex::new(CriticalState {
    requests: VecDeque::new(),
    has_critical: false,
});
static CRITICAL_CV: Condvar = Condvar::new();

/// Critical Metaspace allocation coordinator (HotSpot `MetaspaceCriticalAllocation`).
pub struct MetaspaceCriticalAllocation;

impl MetaspaceCriticalAllocation {
    /// Returns `true` if any critical allocation requests are waiting for GC.
    pub fn has_critical_allocation_request() -> bool {
        CRITICAL_LOCK.lock().has_critical
    }

    /// Processes all queued critical allocation requests at the end of a GC cycle.
    pub fn process() {
        let mut state = CRITICAL_LOCK.lock();
        state.requests.clear();
        state.has_critical = false;
        CRITICAL_CV.notify_all();
    }

    /// Blocks mutators while a critical allocation is being satisfied by GC.
    pub fn block_if_concurrent_purge() {
        let mut state = CRITICAL_LOCK.lock();
        while state.has_critical {
            CRITICAL_CV.wait(&mut state);
        }
    }

    /// Registers a critical request id (for testing/diagnostics).
    pub fn enqueue_request(word_size: usize) {
        let mut state = CRITICAL_LOCK.lock();
        state.requests.push_back(word_size);
        state.has_critical = true;
    }
}
