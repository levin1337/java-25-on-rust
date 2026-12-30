/*
 * Port of OpenJDK 25 HotSpot LogHandle
 * (share/logging/logHandle.hpp)
 */

/// Lightweight handle to a specific `-Xlog` tag set (`LogTargetHandle`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LogTargetHandle {
    pub tag_set_id: usize,
    pub level: u8,
}

impl LogTargetHandle {
    pub const fn new(tag_set_id: usize, level: u8) -> Self {
        Self { tag_set_id, level }
    }
}
