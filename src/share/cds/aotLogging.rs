/*
 * Port of OpenJDK 25 HotSpot AOTLogging
 * (share/cds/aotLogging.hpp)
 */

/// Unified CDS/AOT diagnostic logging helper (`aot_log_*`).
pub struct AOTLogging;

impl AOTLogging {
    pub fn format_aot_message(tag: &str, msg: &str) -> String {
        format!("[aot,{tag}] {msg}")
    }
}
