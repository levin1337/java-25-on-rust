/*
 * Port of OpenJDK 25 HotSpot MetaspaceCounters / CompressedClassSpaceCounters
 * (share/memory/metaspaceCounters.hpp / metaspaceCounters.cpp)
 *
 * Exposes jvmstat / PerfData performance counters for Metaspace capacity,
 * used, min_capacity, and max_capacity.
 */

use crate::share::memory::metaspaceUtils::{MetadataType, MetaspaceUtils};
use std::sync::atomic::{AtomicUsize, Ordering};

/// PerfData counter bundle for Metaspace (HotSpot `MetaspaceCounters`).
#[derive(Debug, Default)]
pub struct MetaspaceCounters {
    min_capacity: AtomicUsize,
    max_capacity: AtomicUsize,
    curr_capacity: AtomicUsize,
    used: AtomicUsize,
}

static GLOBAL_METASPACE_COUNTERS: MetaspaceCounters = MetaspaceCounters::new();
static GLOBAL_CCS_COUNTERS: MetaspaceCounters = MetaspaceCounters::new();

impl MetaspaceCounters {
    pub const fn new() -> Self {
        Self {
            min_capacity: AtomicUsize::new(0),
            max_capacity: AtomicUsize::new(0),
            curr_capacity: AtomicUsize::new(0),
            used: AtomicUsize::new(0),
        }
    }

    pub fn initialize_performance_counters(min_capacity: usize, max_capacity: usize) {
        GLOBAL_METASPACE_COUNTERS
            .min_capacity
            .store(min_capacity, Ordering::Relaxed);
        GLOBAL_METASPACE_COUNTERS
            .max_capacity
            .store(max_capacity, Ordering::Relaxed);
        Self::update_performance_counters();
    }

    pub fn update_performance_counters() {
        GLOBAL_METASPACE_COUNTERS
            .curr_capacity
            .store(MetaspaceUtils::committed_bytes(), Ordering::Relaxed);
        GLOBAL_METASPACE_COUNTERS
            .used
            .store(MetaspaceUtils::used_bytes(), Ordering::Relaxed);
    }

    pub fn global() -> &'static Self {
        &GLOBAL_METASPACE_COUNTERS
    }

    #[inline]
    pub fn min_capacity(&self) -> usize {
        self.min_capacity.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn max_capacity(&self) -> usize {
        self.max_capacity.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn current_capacity(&self) -> usize {
        self.curr_capacity.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn used(&self) -> usize {
        self.used.load(Ordering::Relaxed)
    }
}

/// PerfData counter bundle for Compressed Class Space
/// (HotSpot `CompressedClassSpaceCounters`).
pub struct CompressedClassSpaceCounters;

impl CompressedClassSpaceCounters {
    pub fn initialize_performance_counters(min_capacity: usize, max_capacity: usize) {
        GLOBAL_CCS_COUNTERS
            .min_capacity
            .store(min_capacity, Ordering::Relaxed);
        GLOBAL_CCS_COUNTERS
            .max_capacity
            .store(max_capacity, Ordering::Relaxed);
        Self::update_performance_counters();
    }

    pub fn update_performance_counters() {
        GLOBAL_CCS_COUNTERS.curr_capacity.store(
            MetaspaceUtils::committed_bytes_for(MetadataType::ClassType),
            Ordering::Relaxed,
        );
        GLOBAL_CCS_COUNTERS.used.store(
            MetaspaceUtils::used_bytes_for(MetadataType::ClassType),
            Ordering::Relaxed,
        );
    }

    pub fn global() -> &'static MetaspaceCounters {
        &GLOBAL_CCS_COUNTERS
    }
}
