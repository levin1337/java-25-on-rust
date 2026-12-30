/*
 * Port of OpenJDK 25 HotSpot AOTCacheAccess
 * (share/cds/aotCacheAccess.hpp / aotCacheAccess.cpp)
 */

/// Read/write bridge between AOT cache regions and runtime subsystems (`AOTCacheAccess`).
pub struct AOTCacheAccess;

impl AOTCacheAccess {
    pub fn can_generate_aot_code(is_dumping_aot: bool) -> bool {
        is_dumping_aot
    }
}
