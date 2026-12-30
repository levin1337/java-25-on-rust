/*
 * Port of OpenJDK 25 HotSpot TaskTerminator (Parallel GC Work-Stealing Termination Protocol)
 * (share/gc/shared/taskTerminator.hpp / taskTerminator.cpp)
 */

use std::sync::atomic::{AtomicUsize, Ordering};

/// Port of HotSpot `TaskTerminator`.
pub struct TaskTerminator {
    n_threads: usize,
    offered: AtomicUsize,
}

impl TaskTerminator {
    pub fn new(n_threads: usize) -> Self {
        Self {
            n_threads: n_threads.max(1),
            offered: AtomicUsize::new(0),
        }
    }

    pub fn offer_termination(&self) -> bool {
        let prev = self.offered.fetch_add(1, Ordering::AcqRel);
        if prev + 1 >= self.n_threads {
            return true;
        }
        // Single-threaded fast return or spin until all threads offer
        if self.n_threads == 1 {
            return true;
        }
        while self.offered.load(Ordering::Acquire) < self.n_threads {
            std::thread::yield_now();
        }
        true
    }

    pub fn reset_for_reuse(&self) {
        self.offered.store(0, Ordering::Release);
    }
}
