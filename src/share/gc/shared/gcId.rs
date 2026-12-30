/*
 * Port of OpenJDK 25 HotSpot GCId
 * (share/gc/shared/gcId.hpp / gcId.cpp)
 */

use std::sync::atomic::{AtomicU32, Ordering};

static NEXT_GC_ID: AtomicU32 = AtomicU32::new(0);

/// Monotonic GC cycle identifier (`GCId`).
pub struct GCId;

impl GCId {
    pub const UNDEFINED: u32 = u32::MAX;

    pub fn create() -> u32 {
        NEXT_GC_ID.fetch_add(1, Ordering::Relaxed)
    }

    pub fn peek() -> u32 {
        NEXT_GC_ID.load(Ordering::Relaxed)
    }
}
