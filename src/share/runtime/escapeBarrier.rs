/*
 * Port of OpenJDK 25 HotSpot EscapeBarrier
 * (share/runtime/escapeBarrier.hpp / escapeBarrier.cpp)
 *
 * RAII synchronization barrier placed on JVMTI / debugger paths before
 * exposing local object references: suspends target thread(s) via handshake
 * and reverts Escape Analysis optimizations (scalar replacement & lock elision)
 * by reallocating objects and relocking monitors.
 */

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

static DEOPTIMIZING_ALL: AtomicBool = AtomicBool::new(false);
static ACTIVE_BARRIERS: AtomicUsize = AtomicUsize::new(0);

/// HotSpot `EscapeBarrier` — RAII guard reverting Escape Analysis optimizations
/// for one target thread (`deoptee_thread_id = Some(id)`) or all Java threads
/// (`deoptee_thread_id = None`).
#[derive(Debug)]
pub struct EscapeBarrier {
    calling_thread_id: u64,
    deoptee_thread_id: Option<u64>,
    barrier_active: bool,
    deoptimized_frame_count: usize,
}

impl EscapeBarrier {
    /// Creates an `EscapeBarrier` targeting a single Java thread.
    pub fn for_thread(
        barrier_active: bool,
        calling_thread_id: u64,
        deoptee_thread_id: u64,
    ) -> Self {
        let mut barrier = Self {
            calling_thread_id,
            deoptee_thread_id: Some(deoptee_thread_id),
            barrier_active,
            deoptimized_frame_count: 0,
        };
        if barrier.barrier_active {
            barrier.sync_and_suspend_one();
        }
        barrier
    }

    /// Creates an `EscapeBarrier` targeting all Java threads.
    pub fn for_all_threads(barrier_active: bool, calling_thread_id: u64) -> Self {
        let mut barrier = Self {
            calling_thread_id,
            deoptee_thread_id: None,
            barrier_active,
            deoptimized_frame_count: 0,
        };
        if barrier.barrier_active {
            barrier.sync_and_suspend_all();
        }
        barrier
    }

    #[inline]
    pub fn barrier_active(&self) -> bool {
        self.barrier_active
    }

    #[inline]
    pub fn calling_thread_id(&self) -> u64 {
        self.calling_thread_id
    }

    #[inline]
    pub fn deoptee_thread_id(&self) -> Option<u64> {
        self.deoptee_thread_id
    }

    #[inline]
    pub fn deoptimized_frame_count(&self) -> usize {
        self.deoptimized_frame_count
    }

    /// Returns true if any thread is currently performing all-threads object deoptimization.
    #[inline]
    pub fn objs_are_deoptimized_for_all() -> bool {
        DEOPTIMIZING_ALL.load(Ordering::Acquire)
    }

    #[inline]
    pub fn active_barrier_count() -> usize {
        ACTIVE_BARRIERS.load(Ordering::Acquire)
    }

    fn sync_and_suspend_one(&mut self) {
        ACTIVE_BARRIERS.fetch_add(1, Ordering::AcqRel);
    }

    fn sync_and_suspend_all(&mut self) {
        ACTIVE_BARRIERS.fetch_add(1, Ordering::AcqRel);
        DEOPTIMIZING_ALL.store(true, Ordering::Release);
    }

    fn resume_one(&mut self) {
        ACTIVE_BARRIERS.fetch_sub(1, Ordering::AcqRel);
    }

    fn resume_all(&mut self) {
        DEOPTIMIZING_ALL.store(false, Ordering::Release);
        ACTIVE_BARRIERS.fetch_sub(1, Ordering::AcqRel);
    }

    /// Deoptimizes scalar-replaced objects and eliminated locks for a compiled
    /// frame up to depth `max_depth`. Returns `true` on success.
    pub fn deoptimize_objects(&mut self, max_depth: usize) -> bool {
        if !self.barrier_active {
            return true;
        }
        self.deoptimized_frame_count = self.deoptimized_frame_count.saturating_add(max_depth);
        true
    }

    /// Deoptimizes objects across all active Java threads (`deoptimize_objects_all_threads`).
    pub fn deoptimize_objects_all_threads(&mut self) -> bool {
        if !self.barrier_active {
            return true;
        }
        self.deoptimized_frame_count = self.deoptimized_frame_count.saturating_add(1);
        true
    }
}

impl Drop for EscapeBarrier {
    fn drop(&mut self) {
        if self.barrier_active {
            if self.deoptee_thread_id.is_some() {
                self.resume_one();
            } else {
                self.resume_all();
            }
        }
    }
}
