/*
 * Port of OpenJDK 25 HotSpot SingleWriterSynchronizer
 * (share/utilities/singleWriterSynchronizer.hpp / singleWriterSynchronizer.cpp)
 */

use std::sync::atomic::{AtomicUsize, Ordering};

/// Single-writer / multi-reader epoch synchronizer (`SingleWriterSynchronizer`).
#[derive(Debug, Default)]
pub struct SingleWriterSynchronizer {
    enter_count: AtomicUsize,
    exit_count: AtomicUsize,
}

impl SingleWriterSynchronizer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enter(&self) -> usize {
        self.enter_count.fetch_add(1, Ordering::AcqRel)
    }

    pub fn exit(&self) {
        self.exit_count.fetch_add(1, Ordering::Release);
    }

    pub fn synchronize(&self) {
        let target = self.enter_count.load(Ordering::Acquire);
        while self.exit_count.load(Ordering::Acquire) < target {
            std::hint::spin_loop();
        }
    }
}
