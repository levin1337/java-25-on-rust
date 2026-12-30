/*
 * Port of OpenJDK 25 HotSpot c1_globals
 * (share/c1/c1_globals.hpp)
 */

pub const USE_C1_OPTIMIZE_BLOCKS: bool = true;
pub const USE_C1_GLOBAL_VALUE_NUMBERING: bool = true;
pub const USE_C1_LOCAL_VALUE_NUMBERING: bool = true;
pub const USE_C1_RANGE_CHECK_ELIMINATION: bool = true;
pub const C1_MAX_INLINE_SIZE: i32 = 35;
pub const C1_MAX_TRIVIAL_SIZE: i32 = 6;
pub const C1_MAX_RECURSIVE_INLINE_LEVEL: i32 = 1;
pub const C1_MAX_INLINE_LEVEL: i32 = 9;
pub const C1_PROFILE_BRANCHES: bool = true;
pub const C1_PROFILE_CALLS: bool = true;
pub const C1_PROFILE_INLINED_CALLS: bool = true;
pub const C1_PROFILE_VIRTUAL_CALLS: bool = true;
pub const C1_PROFILE_CHECKCASTS: bool = true;
