/*
 * Port of OpenJDK 25 HotSpot DynamicArchive
 * (share/cds/dynamicArchive.hpp / dynamicArchive.cpp)
 */

use std::sync::atomic::{AtomicBool, Ordering};

static DYNAMIC_DUMP_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Dynamic CDS archive (`-XX:ArchiveClassesAtExit`) coordinator (`DynamicArchive`).
pub struct DynamicArchive;

impl DynamicArchive {
    pub fn is_mapped() -> bool {
        false
    }

    pub fn prepare_for_dynamic_dumping() {
        DYNAMIC_DUMP_REQUESTED.store(true, Ordering::Release);
    }

    pub fn is_dump_requested() -> bool {
        DYNAMIC_DUMP_REQUESTED.load(Ordering::Acquire)
    }
}
