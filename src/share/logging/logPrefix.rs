/*
 * Port of OpenJDK 25 HotSpot LogPrefix
 * (share/logging/logPrefix.hpp)
 */

/// Per-tag-set automatic message prefix (`LogPrefix`, e.g., `GC(id) `).
pub struct LogPrefix;

impl LogPrefix {
    pub fn gc_prefix(gc_id: u32) -> String {
        format!("GC({gc_id}) ")
    }
}
