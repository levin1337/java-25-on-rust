/*
 * Port of OpenJDK 25 HotSpot GCLocker (JNI Critical Region GC deferral)
 * (share/gc/shared/gcLocker.hpp / gcLocker.cpp)
 */

use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};

static JNI_LOCK_COUNT: AtomicI32 = AtomicI32::new(0);
static NEEDS_GC: AtomicBool = AtomicBool::new(false);

/// Port of HotSpot `GCLocker`.
pub struct GCLocker;

impl GCLocker {
    pub fn lock_critical() {
        JNI_LOCK_COUNT.fetch_add(1, Ordering::AcqRel);
    }

    pub fn unlock_critical() -> bool {
        let prev = JNI_LOCK_COUNT.fetch_sub(1, Ordering::AcqRel);
        prev == 1 && NEEDS_GC.swap(false, Ordering::AcqRel)
    }

    pub fn is_active() -> bool {
        JNI_LOCK_COUNT.load(Ordering::Acquire) > 0
    }

    pub fn set_needs_gc() {
        NEEDS_GC.store(true, Ordering::Release);
    }
}
