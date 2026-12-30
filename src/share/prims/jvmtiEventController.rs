/*
 * Port of OpenJDK 25 HotSpot JvmtiEventController
 * (share/prims/jvmtiEventController.hpp / jvmtiEventController.cpp)
 */

use std::sync::atomic::{AtomicU64, Ordering};

static GLOBAL_ENABLED_EVENTS: AtomicU64 = AtomicU64::new(0);

/// Port of HotSpot `JvmtiEventController`.
pub struct JvmtiEventController;

impl JvmtiEventController {
    pub fn set_event_enabled(event_bit: u32, enabled: bool) {
        if event_bit < 64 {
            let mask = 1u64 << event_bit;
            if enabled {
                GLOBAL_ENABLED_EVENTS.fetch_or(mask, Ordering::AcqRel);
            } else {
                GLOBAL_ENABLED_EVENTS.fetch_and(!mask, Ordering::AcqRel);
            }
        }
    }

    pub fn is_enabled(event_bit: u32) -> bool {
        event_bit < 64 && (GLOBAL_ENABLED_EVENTS.load(Ordering::Acquire) & (1u64 << event_bit)) != 0
    }
}
