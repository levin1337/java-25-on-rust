/*
 * Port of OpenJDK 25 HotSpot Metaspace & MetaspaceGC
 * (share/memory/metaspace.hpp / metaspace.cpp)
 * and the Elastic Metaspace allocator (share/memory/metaspace/).
 *
 * Note: In Rust, a module cannot exist simultaneously at `metaspace.rs` and
 * `metaspace/mod.rs` (E0761). Both the top-level `Metaspace`/`MetaspaceGC`
 * facade and the 29 `share/memory/metaspace/` submodules are hosted here.
 */

pub mod binList;
pub mod blockTree;
pub mod chunkHeaderPool;
pub mod chunkManager;
pub mod chunklevel;
pub mod commitLimiter;
pub mod commitMask;
pub mod counters;
pub mod freeBlocks;
pub mod freeChunkList;
pub mod internalStats;
pub mod metablock;
pub mod metachunk;
pub mod metachunkList;
pub mod metaspaceArena;
pub mod metaspaceArenaGrowthPolicy;
pub mod metaspaceCommon;
pub mod metaspaceContext;
pub mod metaspaceDCmd;
pub mod metaspaceReporter;
pub mod metaspaceSettings;
pub mod metaspaceStatistics;
pub mod printCLDMetaspaceInfoClosure;
pub mod printMetaspaceInfoKlassClosure;
pub mod rootChunkArea;
pub mod runningCounters;
pub mod testHelpers;
pub mod virtualSpaceList;
pub mod virtualSpaceNode;

use crate::share::memory::allocation::{align_up, BYTES_PER_WORD, M, MetaWord};
use crate::share::memory::classLoaderMetaspace::ClassLoaderMetaspace;
use crate::share::memory::metaspace::metaspaceArenaGrowthPolicy::MetaspaceSpaceType;
use crate::share::memory::metaspace::metaspaceContext::MetaspaceContext;
use crate::share::memory::metaspace::metaspaceSettings::Settings;
use crate::share::memory::metaspaceCounters::{
    CompressedClassSpaceCounters, MetaspaceCounters,
};
use crate::share::memory::metaspaceTracer::MetaspaceTracer;
use crate::share::memory::metaspaceUtils::{MetadataType, MetaspaceUtils};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub use crate::share::memory::metaspace::metaspaceArenaGrowthPolicy::MetaspaceSpaceType as MetaspaceType;

/// Metaspace GC High-Water Mark controller (HotSpot `MetaspaceGC`).
pub struct MetaspaceGC;

static CAPACITY_UNTIL_GC: AtomicUsize = AtomicUsize::new(21 * M);
static SHRINK_FACTOR: AtomicUsize = AtomicUsize::new(0);
static MAX_METASPACE_SIZE: AtomicUsize = AtomicUsize::new(usize::MAX);
static METASPACE_INITIALIZED: AtomicBool = AtomicBool::new(false);

impl MetaspaceGC {
    pub fn initialize(initial_threshold_bytes: usize, max_metaspace_bytes: usize) {
        let hwm = initial_threshold_bytes.max(1 * M);
        CAPACITY_UNTIL_GC.store(hwm, Ordering::Relaxed);
        MAX_METASPACE_SIZE.store(
            if max_metaspace_bytes == 0 {
                usize::MAX
            } else {
                max_metaspace_bytes
            },
            Ordering::Relaxed,
        );
    }

    #[inline]
    pub fn capacity_until_gc() -> usize {
        CAPACITY_UNTIL_GC.load(Ordering::Relaxed)
    }

    /// Increases `capacity_until_gc` by `v` bytes if within `MaxMetaspaceSize`.
    /// Returns `Some((old, new))` on success, `None` if limit would be exceeded.
    pub fn inc_capacity_until_gc(v: usize) -> Option<(usize, usize)> {
        let max = MAX_METASPACE_SIZE.load(Ordering::Relaxed);
        let mut cur = CAPACITY_UNTIL_GC.load(Ordering::Relaxed);
        loop {
            let new_val = cur.saturating_add(v);
            if new_val > max {
                return None;
            }
            match CAPACITY_UNTIL_GC.compare_exchange_weak(
                cur,
                new_val,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => {
                    MetaspaceTracer::global().report_gc_threshold(cur, new_val, "inc_capacity");
                    return Some((cur, new_val));
                }
                Err(actual) => cur = actual,
            }
        }
    }

    /// Decreases `capacity_until_gc` by `v` bytes.
    pub fn dec_capacity_until_gc(v: usize) -> usize {
        let old = CAPACITY_UNTIL_GC.fetch_sub(v.min(Self::capacity_until_gc()), Ordering::AcqRel);
        let new_val = old.saturating_sub(v);
        MetaspaceTracer::global().report_gc_threshold(old, new_val, "dec_capacity");
        new_val
    }

    /// Recomputes `capacity_until_gc` after a GC cycle (HotSpot `compute_new_size`).
    pub fn compute_new_size(min_free_ratio: usize, max_free_ratio: usize) {
        let used = MetaspaceUtils::committed_bytes();
        let min_pct = min_free_ratio.clamp(1, 99) as f64 / 100.0;
        let max_pct = max_free_ratio.clamp(1, 99) as f64 / 100.0;

        let desired_min = ((used as f64) / (1.0 - min_pct)) as usize;
        let desired_max = ((used as f64) / (1.0 - max_pct)) as usize;

        let cur = Self::capacity_until_gc();
        let max_limit = MAX_METASPACE_SIZE.load(Ordering::Relaxed);
        let target = align_up(
            desired_min.max(1 * M).min(desired_max.max(desired_min)),
            64 * 1024,
        )
        .min(max_limit);

        if target != cur {
            CAPACITY_UNTIL_GC.store(target, Ordering::Relaxed);
            MetaspaceTracer::global().report_gc_threshold(cur, target, "compute_new_size");
        }
        SHRINK_FACTOR.store(0, Ordering::Relaxed);
    }

    /// Returns how many additional words can be committed before triggering a Metadata GC.
    pub fn allowed_expansion() -> usize {
        let committed = MetaspaceUtils::committed_bytes();
        let hwm = Self::capacity_until_gc();
        hwm.saturating_sub(committed) / BYTES_PER_WORD
    }
}

/// Top-level JVM Metaspace facade (HotSpot `Metaspace`).
pub struct Metaspace;

impl Metaspace {
    pub fn ergo_initialize() {
        Settings::ergo_initialize();
    }

    pub fn global_initialize() {
        if METASPACE_INITIALIZED.swap(true, Ordering::AcqRel) {
            return;
        }
        let _ = MetaspaceContext::context_nonclass();
        let _ = MetaspaceContext::context_class();
        MetaspaceGC::initialize(21 * M, usize::MAX);
        MetaspaceCounters::initialize_performance_counters(0, usize::MAX);
        CompressedClassSpaceCounters::initialize_performance_counters(0, usize::MAX);
    }

    pub fn initialized() -> bool {
        METASPACE_INITIALIZED.load(Ordering::Acquire)
    }

    /// Allocates `word_size` MetaWords from `clm`.
    pub fn allocate(
        clm: &ClassLoaderMetaspace,
        word_size: usize,
        mdtype: MetadataType,
    ) -> *mut MetaWord {
        if !Self::initialized() {
            Self::global_initialize();
        }
        let p = clm.allocate(word_size, mdtype);
        if p.is_null() {
            Self::report_metadata_oome("ClassLoader", false, word_size, mdtype);
        }
        p
    }

    /// Purges completely free VirtualSpaceNodes in both non-class and class contexts.
    pub fn purge() -> usize {
        let a = MetaspaceContext::context_nonclass().purge();
        let b = MetaspaceContext::context_class().purge();
        MetaspaceCounters::update_performance_counters();
        CompressedClassSpaceCounters::update_performance_counters();
        a + b
    }

    pub fn report_metadata_oome(
        loader_name: &str,
        hidden_class: bool,
        word_size: usize,
        mdtype: MetadataType,
    ) {
        MetaspaceTracer::global().report_metaspace_allocation_failure(
            loader_name,
            hidden_class,
            word_size,
            mdtype,
        );
    }

    pub fn create_class_loader_metaspace(
        space_type: MetaspaceSpaceType,
        loader_name: impl Into<String>,
    ) -> ClassLoaderMetaspace {
        if !Self::initialized() {
            Self::global_initialize();
        }
        ClassLoaderMetaspace::new(space_type, loader_name)
    }

    #[inline]
    pub fn used_bytes() -> usize {
        MetaspaceUtils::used_bytes()
    }

    #[inline]
    pub fn committed_bytes() -> usize {
        MetaspaceUtils::committed_bytes()
    }

    #[inline]
    pub fn reserved_bytes() -> usize {
        MetaspaceUtils::reserved_bytes()
    }
}
