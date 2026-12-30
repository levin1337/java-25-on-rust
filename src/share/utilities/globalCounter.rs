/*
 * Port of OpenJDK 25 HotSpot GlobalCounter (RCU-style critical section sync)
 * (share/utilities/globalCounter.hpp / globalCounter.cpp)
 */

use std::sync::atomic::{AtomicU64, Ordering};

static GLOBAL_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Port of HotSpot `GlobalCounter`.
pub struct GlobalCounter;

impl GlobalCounter {
    pub fn critical_section_begin() -> u64 {
        GLOBAL_COUNTER.load(Ordering::Acquire) | 1
    }

    pub fn critical_section_end(_context: u64) {
        std::sync::atomic::fence(Ordering::Release);
    }

    pub fn write_synchronize() {
        GLOBAL_COUNTER.fetch_add(2, Ordering::SeqCst);
    }
}
