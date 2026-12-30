/*
 * Port of OpenJDK 25 HotSpot jniFastGetField
 * (share/prims/jniFastGetField.hpp / jniFastGetField.cpp)
 */

use std::sync::atomic::{AtomicU64, Ordering};

static SAFEPOINT_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Port of HotSpot `JNI_FastGetField` speculative lock-free JNI primitive field getter.
pub struct JniFastGetField;

impl JniFastGetField {
    pub fn safepoint_counter() -> u64 {
        SAFEPOINT_COUNTER.load(Ordering::Acquire)
    }

    pub fn bump_safepoint_counter() {
        SAFEPOINT_COUNTER.fetch_add(1, Ordering::AcqRel);
    }
}
