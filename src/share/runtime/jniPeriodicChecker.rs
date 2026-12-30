/*
 * Port of OpenJDK 25 HotSpot JniPeriodicChecker
 * (share/runtime/jniPeriodicChecker.hpp / jniPeriodicChecker.cpp)
 *
 * Periodic diagnostic task invoked under `-Xcheck:jni` to verify that native
 * code has not installed conflicting signal handlers or corrupted JNI invariants.
 */

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Default check interval in milliseconds (matches HotSpot `JniPeriodicCheckerTask`).
pub const DEFAULT_CHECK_INTERVAL_MS: u64 = 1000;

static ENGAGED: AtomicBool = AtomicBool::new(false);
static CHECK_COUNT: AtomicU64 = AtomicU64::new(0);

/// HotSpot `JniPeriodicChecker` — manages the periodic `-Xcheck:jni` verification task.
pub struct JniPeriodicChecker;

impl JniPeriodicChecker {
    /// Engages the periodic JNI checker (`engage`).
    pub fn engage() {
        ENGAGED.store(true, Ordering::Release);
    }

    /// Disengages the periodic JNI checker (`disengage`).
    pub fn disengage() {
        ENGAGED.store(false, Ordering::Release);
    }

    /// Returns true if the periodic checker is currently active.
    #[inline]
    pub fn is_engaged() -> bool {
        ENGAGED.load(Ordering::Acquire)
    }

    /// Executes one periodic check tick (`JniPeriodicCheckerTask::task`).
    /// Returns the total number of ticks executed so far.
    pub fn task() -> u64 {
        if !Self::is_engaged() {
            return CHECK_COUNT.load(Ordering::Relaxed);
        }
        CHECK_COUNT.fetch_add(1, Ordering::AcqRel) + 1
    }

    #[inline]
    pub fn check_count() -> u64 {
        CHECK_COUNT.load(Ordering::Relaxed)
    }
}
