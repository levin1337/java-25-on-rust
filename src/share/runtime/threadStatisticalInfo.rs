/*
 * Port of OpenJDK 25 HotSpot ThreadStatisticalInfo
 * (share/runtime/threadStatisticalInfo.hpp)
 *
 * Tracks per-thread creation timestamp and allocation/runtime statistics.
 */

use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy)]
pub struct ThreadStatisticalInfo {
    start_time_stamp_ms: u64,
    define_class_count: u64,
}

impl ThreadStatisticalInfo {
    pub fn new() -> Self {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        Self {
            start_time_stamp_ms: now_ms,
            define_class_count: 0,
        }
    }

    #[inline]
    pub fn get_elapsed_time_ms(&self) -> u64 {
        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(self.start_time_stamp_ms);
        now_ms.saturating_sub(self.start_time_stamp_ms)
    }

    #[inline]
    pub fn get_define_class_count(&self) -> u64 {
        self.define_class_count
    }

    #[inline]
    pub fn incr_define_class_count(&mut self) {
        self.define_class_count += 1;
    }
}

impl Default for ThreadStatisticalInfo {
    fn default() -> Self {
        Self::new()
    }
}
